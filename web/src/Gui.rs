// Port of Gui.hpp + Gui.cpp: message instruction helpers, GUI message VM,
// GuiView layout/lifecycle/update, stage-message interpreter, reset/cleanup
// owners and globals. The draw owner lives in GuiDraw.rs, message construction
// in GuiMessage.rs, text/stage-route leaves in GuiMessageLeaves.rs and score
// display helpers in GuiScoreDisplay.rs.
//
// Cross-TU aliases consolidated here:
//   - `g_GameAnimationSlots` is a re-export of StageLifecycle::g_StagePrimary
//     (the real GameManager/StageLifecycle owner), not a separate placeholder.
//   - `EnemyEffectWaitManager` now carries the full EnemyLaser.hpp layout
//     (including `cancelPosition` at native +0x440).
//
// Unported external owners (FrontEnd.cpp / ResultMenu.cpp) are represented by
// local todo!() stubs with their original names.

use core::ffi::c_void;
use core::ptr::{null_mut, null};

use crate::AnmLoadedStartScript::StartAnmLoadedScript;
use crate::AnmManager::{
    g_AnmGameSpeed, g_AnmRenderManagerView, g_AsciiManagerView, AddVmToPrimaryBack,
    AnmFloat3View, AnmLoadedView, AnmRenderManagerView, AnmVmLayerNodeView, AnmVmTimerView,
    AnmVmView, AsciiManagerView,
};
use crate::AnmVmId::AnmVmIdView;
use crate::Chain::{ChainElem};
use crate::EnemySoundQueue::EnemySoundQueueView;
use crate::GameScoreState::g_GameScoreState;
use crate::GameStageDescriptor::current_stage_update;
use crate::Main::MainSupervisorView;

// ---------------------------------------------------------------------------
// GuiMessage instruction view (variable sized records)
// ---------------------------------------------------------------------------

pub type GuiMessageInstructionView = u8;

// C++ inline: unsigned short GuiMessageInstructionTime(const u8 *p)
pub fn GuiMessageInstructionTime(p: *const GuiMessageInstructionView) -> u16 {
    unsafe { u16::from_le_bytes([*p, *p.add(1)]) }
}

// C++ inline: unsigned char GuiMessageInstructionOpcode(const u8 *p)
pub fn GuiMessageInstructionOpcode(p: *const GuiMessageInstructionView) -> u8 {
    unsafe { *p.add(2) }
}

// C++ inline: unsigned char *GuiMessageInstructionPayload(u8 *p)
pub fn GuiMessageInstructionPayload(p: *mut GuiMessageInstructionView) -> *mut u8 {
    p.wrapping_add(4)
}

// C++ inline: int GuiMessageInstructionIntArgument(const u8 *p)
pub fn GuiMessageInstructionIntArgument(p: *const GuiMessageInstructionView) -> i32 {
    unsafe {
        let mut bytes = [0u8; 4];
        core::ptr::copy_nonoverlapping(p.add(4), bytes.as_mut_ptr(), 4);
        i32::from_le_bytes(bytes)
    }
}

// C++ inline: GuiMessageInstructionView *GuiMessageInstructionNext(u8 *p)
// Encoded instruction lengths advance a native, wrapping 32-bit address.
pub fn GuiMessageInstructionNext(
    p: *mut GuiMessageInstructionView,
) -> *mut GuiMessageInstructionView {
    unsafe {
        let payloadSize = *p.add(3) as usize;
        (p as usize)
            .wrapping_add(4)
            .wrapping_add(payloadSize) as *mut GuiMessageInstructionView
    }
}

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiMessageVmIdSlot {
    GUI_MESSAGE_PLAYER_PORTRAIT = 0,
    GUI_MESSAGE_ENEMY_PORTRAIT = 1,
    GUI_MESSAGE_TEXT_BOX = 2,
    GUI_MESSAGE_TEXT_LINE_0 = 3,
    GUI_MESSAGE_TEXT_LINE_1 = 4,
    GUI_MESSAGE_ENEMY_NAME = 5,
    GUI_MESSAGE_VM_COUNT = 6,
}

// Unqualified slot indices matching the C++ enumerators for array indexing.
pub const GUI_MESSAGE_PLAYER_PORTRAIT: usize = 0;
pub const GUI_MESSAGE_ENEMY_PORTRAIT: usize = 1;
pub const GUI_MESSAGE_TEXT_BOX: usize = 2;
pub const GUI_MESSAGE_TEXT_LINE_0: usize = 3;
pub const GUI_MESSAGE_TEXT_LINE_1: usize = 4;
pub const GUI_MESSAGE_ENEMY_NAME: usize = 5;
pub const GUI_MESSAGE_VM_COUNT: usize = 6;

// Gui.cpp local opcode enum (24-opcode stage-message interpreter).
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiMessageOpcodeView {
    GUI_MSG_END = 0,
    GUI_MSG_SHOW_PLAYER_PORTRAIT = 1,
    GUI_MSG_SHOW_ENEMY_PORTRAIT = 2,
    GUI_MSG_SHOW_TEXT_BOX = 3,
    GUI_MSG_HIDE_PLAYER_PORTRAIT = 4,
    GUI_MSG_HIDE_ENEMY_PORTRAIT = 5,
    GUI_MSG_HIDE_TEXT = 6,
    GUI_MSG_SET_SIDE_0 = 7,
    GUI_MSG_SET_SIDE_1 = 8,
    GUI_MSG_SET_SKIPPABLE = 9,
    GUI_MSG_WAIT = 10,
    GUI_MSG_INPUT_COOLDOWN = 11,
    GUI_MSG_PLAYER_PORTRAIT_SPRITES = 12,
    GUI_MSG_ENEMY_PORTRAIT_SPRITES = 13,
    GUI_MSG_TEXT_LINE_0 = 14,
    GUI_MSG_TEXT_LINE_1 = 15,
    GUI_MSG_TEXT_LINE_ALTERNATING = 16,
    GUI_MSG_HIDE_TEXT_LINES = 17,
    GUI_MSG_EVENT_18 = 18,
    GUI_MSG_ENEMY_NAME = 19,
    GUI_MSG_COMPLETE_STAGE = 20,
    GUI_MSG_EVENT_21 = 21,
    GUI_MSG_PLAYER_PORTRAIT_EXIT = 22,
    GUI_MSG_ENEMY_PORTRAIT_EXIT = 23,
}

pub const GUI_MSG_END: i32 = GuiMessageOpcodeView::GUI_MSG_END as i32;
pub const GUI_MSG_SHOW_PLAYER_PORTRAIT: i32 =
    GuiMessageOpcodeView::GUI_MSG_SHOW_PLAYER_PORTRAIT as i32;
pub const GUI_MSG_SHOW_ENEMY_PORTRAIT: i32 =
    GuiMessageOpcodeView::GUI_MSG_SHOW_ENEMY_PORTRAIT as i32;
pub const GUI_MSG_SHOW_TEXT_BOX: i32 = GuiMessageOpcodeView::GUI_MSG_SHOW_TEXT_BOX as i32;
pub const GUI_MSG_HIDE_PLAYER_PORTRAIT: i32 =
    GuiMessageOpcodeView::GUI_MSG_HIDE_PLAYER_PORTRAIT as i32;
pub const GUI_MSG_HIDE_ENEMY_PORTRAIT: i32 =
    GuiMessageOpcodeView::GUI_MSG_HIDE_ENEMY_PORTRAIT as i32;
pub const GUI_MSG_HIDE_TEXT: i32 = GuiMessageOpcodeView::GUI_MSG_HIDE_TEXT as i32;
pub const GUI_MSG_SET_SIDE_0: i32 = GuiMessageOpcodeView::GUI_MSG_SET_SIDE_0 as i32;
pub const GUI_MSG_SET_SIDE_1: i32 = GuiMessageOpcodeView::GUI_MSG_SET_SIDE_1 as i32;
pub const GUI_MSG_SET_SKIPPABLE: i32 = GuiMessageOpcodeView::GUI_MSG_SET_SKIPPABLE as i32;
pub const GUI_MSG_WAIT: i32 = GuiMessageOpcodeView::GUI_MSG_WAIT as i32;
pub const GUI_MSG_INPUT_COOLDOWN: i32 = GuiMessageOpcodeView::GUI_MSG_INPUT_COOLDOWN as i32;
pub const GUI_MSG_PLAYER_PORTRAIT_SPRITES: i32 =
    GuiMessageOpcodeView::GUI_MSG_PLAYER_PORTRAIT_SPRITES as i32;
pub const GUI_MSG_ENEMY_PORTRAIT_SPRITES: i32 =
    GuiMessageOpcodeView::GUI_MSG_ENEMY_PORTRAIT_SPRITES as i32;
pub const GUI_MSG_TEXT_LINE_0: i32 = GuiMessageOpcodeView::GUI_MSG_TEXT_LINE_0 as i32;
pub const GUI_MSG_TEXT_LINE_1: i32 = GuiMessageOpcodeView::GUI_MSG_TEXT_LINE_1 as i32;
pub const GUI_MSG_TEXT_LINE_ALTERNATING: i32 =
    GuiMessageOpcodeView::GUI_MSG_TEXT_LINE_ALTERNATING as i32;
pub const GUI_MSG_HIDE_TEXT_LINES: i32 = GuiMessageOpcodeView::GUI_MSG_HIDE_TEXT_LINES as i32;
pub const GUI_MSG_EVENT_18: i32 = GuiMessageOpcodeView::GUI_MSG_EVENT_18 as i32;
pub const GUI_MSG_ENEMY_NAME: i32 = GuiMessageOpcodeView::GUI_MSG_ENEMY_NAME as i32;
pub const GUI_MSG_COMPLETE_STAGE: i32 = GuiMessageOpcodeView::GUI_MSG_COMPLETE_STAGE as i32;
pub const GUI_MSG_EVENT_21: i32 = GuiMessageOpcodeView::GUI_MSG_EVENT_21 as i32;
pub const GUI_MSG_PLAYER_PORTRAIT_EXIT: i32 =
    GuiMessageOpcodeView::GUI_MSG_PLAYER_PORTRAIT_EXIT as i32;
pub const GUI_MSG_ENEMY_PORTRAIT_EXIT: i32 =
    GuiMessageOpcodeView::GUI_MSG_ENEMY_PORTRAIT_EXIT as i32;

pub const GUI_VM_RENDER_LAYER: u32 = 15;
pub const GUI_INPUT_ADVANCE: u32 = 0x100;
pub const GUI_INPUT_CANCEL_MASK: u32 = 0x1001;
pub const GUI_ANM_DELETE_FLAG: u32 = 0x04000000;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiMessageFlagBitsView {
    pub value: u32,
}

impl GuiMessageFlagBitsView {
    pub fn skippable(&self) -> u32 {
        self.value & 1
    }

    pub fn set_skippable(&mut self, value: u8) {
        self.value = (self.value & !1u32) | ((value & 1) as u32);
    }
}

// Portrait commands carry a four-byte operand after the packed header.
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct GuiMessageSpriteCommandView {
    pub time: u16,
    pub opcode: u8,
    pub payloadSize: u8,
    pub operand: i32,
}

// Message VM slots are cleared by the whole-object initialization, not by
// six preliminary AnmVmIdView default-constructor stores. Keep the same
// four-byte ID and forward existing VM-id operations to its view.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct GuiMessageVmIdStorageView {
    pub value: i32,
}

impl GuiMessageVmIdStorageView {
    // C++ GuiMessageVmIdStorageView() {}
    pub const fn new() -> Self {
        Self { value: 0 }
    }

    // C++ operator=(AnmVmIdView id)
    pub fn set_id(&mut self, id: AnmVmIdView) {
        self.value = id.value;
    }

    pub fn from_id(id: AnmVmIdView) -> Self {
        Self { value: id.value }
    }

    // C++ operator AnmVmIdView() const
    pub fn as_id(&self) -> AnmVmIdView {
        AnmVmIdView::from_value(self.value)
    }

    // C++ operator&() returns reinterpret_cast<AnmVmIdView *>(this).
    // AnmVmIdView is a single #[repr(C)] 32-bit word, so the overlay is exact.
    pub fn as_id_mut(&mut self) -> &mut AnmVmIdView {
        unsafe { &mut *(&mut self.value as *mut i32 as *mut AnmVmIdView) }
    }

    pub fn as_id_ptr(&mut self) -> *mut AnmVmIdView {
        &mut self.value as *mut i32 as *mut AnmVmIdView
    }

    pub fn SetInterrupt(&mut self, interrupt: i16) {
        self.as_id().SetInterrupt(interrupt);
    }
}

// Target 0x00415B00 constructs this exact 0x90-byte message interpreter.
#[repr(C)]
pub struct GuiMessageVmView {
    pub messageIndex: i32,
    pub lifetimeTimer: AnmVmTimerView,
    pub instructionTimer: AnmVmTimerView,
    pub waitTimer: AnmVmTimerView,
    pub vmIds: [GuiMessageVmIdStorageView; GUI_MESSAGE_VM_COUNT],
    pub unknown58: i32,
    pub currentInstruction: *mut GuiMessageInstructionView,
    pub textPositions: [AnmFloat3View; 2],
    pub inputCooldown: i32,
    pub flags: u32,
    pub alternatingLine: i32,
    pub activeSide: i32,
    pub textColors: [u32; 2],
}

impl GuiMessageVmView {
    // Zeroed storage helper for tests/construction.
    pub fn zeroed() -> Self {
        unsafe { core::mem::MaybeUninit::<GuiMessageVmView>::zeroed().assume_init() }
    }

    // Gui.cpp: GuiMessageVmView::Run (target 0x00415E90).
    pub fn Run(message: *mut GuiMessageVmView) -> i32 {
        unsafe {
            let stageState = GuiStageStatePtr();
            if (*message).inputCooldown > 0 {
                (*message).inputCooldown -= 1;
            }

            if ((*message).flags & 1) != 0
                && (g_GuiInputCurrent & GUI_INPUT_ADVANCE) != 0
            {
                let time =
                    GuiMessageInstructionTime((*message).currentInstruction) as i32;
                (*message).instructionTimer.SetCurrent(time);
            }

            while (*message).instructionTimer.current
                >= GuiMessageInstructionTime((*message).currentInstruction) as i32
            {
                let instruction = (*message).currentInstruction;
                let opcode = GuiMessageInstructionOpcode(instruction) as i32;
                match opcode {
                    GUI_MSG_TEXT_LINE_0 => {
                        let id = (*message).vmIds[GUI_MESSAGE_TEXT_LINE_0].as_id_ptr();
                        DrawGuiMessageTextLine(message, id);
                    }
                    GUI_MSG_TEXT_LINE_1 => {
                        let id = (*message).vmIds[GUI_MESSAGE_TEXT_LINE_1].as_id_ptr();
                        DrawGuiMessageTextLine(message, id);
                    }
                    GUI_MSG_TEXT_LINE_ALTERNATING => {
                        if (*message).alternatingLine == 0 {
                            GuiDrawMessageLiteralLine(
                                message,
                                GUI_MESSAGE_TEXT_LINE_0,
                                b" \0".as_ptr(),
                            );
                            GuiDrawMessageLiteralLine(
                                message,
                                GUI_MESSAGE_TEXT_LINE_1,
                                b" \0".as_ptr(),
                            );
                            GuiDrawMessageDecodedLine(message, GUI_MESSAGE_TEXT_LINE_0);
                            crate::Player::PlayerSetShotVmInterrupt2(
                                (*message).vmIds[GUI_MESSAGE_TEXT_LINE_0].as_id_ptr()
                                    as *mut u32,
                            );
                            crate::Player::ResultMenuPendingThree(
                                (*message).vmIds[GUI_MESSAGE_TEXT_LINE_1].as_id_ptr(),
                            );
                            (*message).alternatingLine =
                                (*message).alternatingLine.wrapping_add(1);
                        } else {
                            GuiDrawMessageDecodedLine(message, GUI_MESSAGE_TEXT_LINE_1);
                            crate::Player::PlayerSetShotVmInterrupt2(
                                (*message).vmIds[GUI_MESSAGE_TEXT_LINE_1].as_id_ptr()
                                    as *mut u32,
                            );
                            (*message).alternatingLine = 0;
                        }
                    }
                    GUI_MSG_HIDE_TEXT_LINES => {
                        crate::Player::ResultMenuPendingThree(
                            (*message).vmIds[GUI_MESSAGE_TEXT_LINE_0].as_id_ptr(),
                        );
                        crate::Player::ResultMenuPendingThree(
                            (*message).vmIds[GUI_MESSAGE_TEXT_LINE_1].as_id_ptr(),
                        );
                    }
                    GUI_MSG_SHOW_TEXT_BOX => {
                        let gui = g_GuiView;
                        if !gui.is_null() {
                            let loaded = (*gui).frontAnm;
                            (*message).vmIds[GUI_MESSAGE_TEXT_BOX].value =
                                GuiCreateVariant0(loaded, 0x5a);
                        }
                    }
                    GUI_MSG_SHOW_PLAYER_PORTRAIT => {
                        let character = *stageState.add(10);
                        if character == 0 || character == 1 {
                            let player = GuiPlayer();
                            if !player.is_null() {
                                let loaded =
                                    (*player).resource as *mut AnmLoadedView;
                                (*message).vmIds[GUI_MESSAGE_PLAYER_PORTRAIT].value =
                                    GuiCreateVariant0(loaded, 0x1d);
                            }
                        }
                    }
                    GUI_MSG_SHOW_ENEMY_PORTRAIT => {
                        let stage = *stageState.add(15);
                        let character = *stageState.add(10);
                        if stage == 6 {
                            if character == 0 || character == 1 {
                                let enemy = g_EnemyManager;
                                if !enemy.is_null() {
                                    let loaded = (*enemy).effectResources[2]
                                        as *mut AnmLoadedView;
                                    (*message).vmIds[GUI_MESSAGE_ENEMY_PORTRAIT]
                                        .value = GuiCreateVariant0(loaded, 0x20);
                                }
                            }
                        } else if stage == 7 && (*message).messageIndex < 1 {
                            if character == 0 || character == 1 {
                                let enemy = g_EnemyManager;
                                if !enemy.is_null() {
                                    let loaded = (*enemy).effectResources[2]
                                        as *mut AnmLoadedView;
                                    (*message).vmIds[GUI_MESSAGE_ENEMY_PORTRAIT]
                                        .value = GuiCreateVariant0(loaded, 0x25);
                                }
                            }
                        } else if character == 0 || character == 1 {
                            let player = GuiPlayer();
                            if !player.is_null() {
                                let loaded =
                                    (*player).resource as *mut AnmLoadedView;
                                (*message).vmIds[GUI_MESSAGE_ENEMY_PORTRAIT].value =
                                    GuiCreateVariant0(loaded, 0x1e);
                            }
                        }
                    }
                    GUI_MSG_PLAYER_PORTRAIT_EXIT => {
                        (*message).vmIds[GUI_MESSAGE_PLAYER_PORTRAIT].SetInterrupt(7);
                    }
                    GUI_MSG_ENEMY_PORTRAIT_EXIT => {
                        (*message).vmIds[GUI_MESSAGE_ENEMY_PORTRAIT].SetInterrupt(7);
                    }
                    GUI_MSG_HIDE_PLAYER_PORTRAIT => {
                        crate::VmIdInterrupt::EnemyMarkPendingInterrupt(
                            &mut (*message).vmIds[GUI_MESSAGE_PLAYER_PORTRAIT].value
                                as *mut i32,
                        );
                        (*message).vmIds[GUI_MESSAGE_PLAYER_PORTRAIT].value = 0;
                    }
                    GUI_MSG_HIDE_ENEMY_PORTRAIT => {
                        crate::VmIdInterrupt::EnemyMarkPendingInterrupt(
                            &mut (*message).vmIds[GUI_MESSAGE_ENEMY_PORTRAIT].value
                                as *mut i32,
                        );
                        (*message).vmIds[GUI_MESSAGE_ENEMY_PORTRAIT].value = 0;
                        crate::VmIdInterrupt::EnemyMarkPendingInterrupt(
                            &mut (*message).vmIds[GUI_MESSAGE_ENEMY_NAME].value
                                as *mut i32,
                        );
                    }
                    GUI_MSG_HIDE_TEXT => {
                        crate::VmIdInterrupt::EnemyMarkPendingInterrupt(
                            &mut (*message).vmIds[GUI_MESSAGE_TEXT_BOX].value
                                as *mut i32,
                        );
                        crate::VmIdInterrupt::EnemyMarkPendingInterrupt(
                            &mut (*message).vmIds[GUI_MESSAGE_TEXT_LINE_0].value
                                as *mut i32,
                        );
                        crate::VmIdInterrupt::EnemyMarkPendingInterrupt(
                            &mut (*message).vmIds[GUI_MESSAGE_TEXT_LINE_1].value
                                as *mut i32,
                        );
                    }
                    GUI_MSG_SET_SIDE_0 => {
                        crate::Player::ResultMenuPendingThree(
                            (*message).vmIds[GUI_MESSAGE_ENEMY_PORTRAIT].as_id_ptr(),
                        );
                        crate::Player::PlayerSetShotVmInterrupt2(
                            (*message).vmIds[GUI_MESSAGE_PLAYER_PORTRAIT].as_id_ptr()
                                as *mut u32,
                        );
                        (*message).activeSide = 0;
                        let manager = g_AnmRenderManagerView;
                        if !manager.is_null() {
                            let line0Id =
                                (*message).vmIds[GUI_MESSAGE_TEXT_LINE_0].as_id();
                            (*manager).SetVmPosition(
                                line0Id,
                                &(*message).textPositions[0],
                            );
                            let line1Id =
                                (*message).vmIds[GUI_MESSAGE_TEXT_LINE_1].as_id();
                            let side = GuiMessageSideTextPosition(message);
                            if !side.is_null() {
                                (*manager).SetVmPosition(line1Id, &*side);
                            }
                        }
                        (*message).alternatingLine = 0;
                    }
                    GUI_MSG_SET_SIDE_1 => {
                        crate::Player::ResultMenuPendingThree(
                            (*message).vmIds[GUI_MESSAGE_PLAYER_PORTRAIT].as_id_ptr(),
                        );
                        crate::Player::PlayerSetShotVmInterrupt2(
                            (*message).vmIds[GUI_MESSAGE_ENEMY_PORTRAIT].as_id_ptr()
                                as *mut u32,
                        );
                        (*message).activeSide = 1;
                        let manager = g_AnmRenderManagerView;
                        if !manager.is_null() {
                            let line0Id =
                                (*message).vmIds[GUI_MESSAGE_TEXT_LINE_0].as_id();
                            (*manager).SetVmPosition(
                                line0Id,
                                &(*message).textPositions[1],
                            );
                            let line1Id =
                                (*message).vmIds[GUI_MESSAGE_TEXT_LINE_1].as_id();
                            let side = GuiMessageSideTextPosition(message);
                            if !side.is_null() {
                                (*manager).SetVmPosition(line1Id, &*side);
                            }
                        }
                        (*message).alternatingLine = 0;
                    }
                    GUI_MSG_SET_SKIPPABLE => {
                        let payload = GuiMessageInstructionPayload(instruction);
                        let mut bits = GuiMessageFlagBitsView {
                            value: (*message).flags,
                        };
                        bits.set_skippable(*payload);
                        (*message).flags = bits.value;
                    }
                    GUI_MSG_PLAYER_PORTRAIT_SPRITES => {
                        let character = *stageState.add(10);
                        let operand = GuiMessageSpriteCommandOperand(instruction) as u32;
                        match character {
                            0 => {
                                let id1 = ResultMenuFindScript(
                                    (*message).vmIds[GUI_MESSAGE_PLAYER_PORTRAIT]
                                        .as_id_ptr(),
                                    0x17,
                                );
                                id1.SetSprite(operand.wrapping_add(0x34) as i32);
                                let id2 = ResultMenuFindScript(
                                    (*message).vmIds[GUI_MESSAGE_PLAYER_PORTRAIT]
                                        .as_id_ptr(),
                                    0x1a,
                                );
                                id2.SetSprite(operand.wrapping_add(0x3c) as i32);
                            }
                            1 => {
                                let id1 = ResultMenuFindScript(
                                    (*message).vmIds[GUI_MESSAGE_PLAYER_PORTRAIT]
                                        .as_id_ptr(),
                                    0x17,
                                );
                                id1.SetSprite(operand.wrapping_add(0x2d) as i32);
                                let id2 = ResultMenuFindScript(
                                    (*message).vmIds[GUI_MESSAGE_PLAYER_PORTRAIT]
                                        .as_id_ptr(),
                                    0x1a,
                                );
                                id2.SetSprite(operand.wrapping_add(0x35) as i32);
                            }
                            _ => {}
                        }
                    }
                    GUI_MSG_ENEMY_PORTRAIT_SPRITES => {
                        GuiMessageEnemyPortraitSprites(message, instruction);
                    }
                    GUI_MSG_WAIT => {
                        if (*message).waitTimer.current <= 0 {
                            let argument = GuiMessageInstructionIntArgument(instruction);
                            (*message).waitTimer.SetCurrent(argument);
                        }
                        (*message).waitTimer.Add(-1.0f32);
                        if (g_GuiInputEdges & GUI_INPUT_CANCEL_MASK) == 0
                            && (*message).waitTimer.current > 0
                        {
                            if ((*message).flags & 1) == 0
                                || (g_GuiInputCurrent & GUI_INPUT_ADVANCE) == 0
                            {
                                return 0;
                            }
                            (*message).waitTimer.SetCurrent(0);
                            (*message).alternatingLine = 0;
                        } else {
                            let sound = core::ptr::addr_of_mut!(
                                crate::Main::g_MainSoundOwner
                            ) as *mut EnemySoundQueueView;
                            (*sound).QueueSoundSample(0, 0);
                            (*message).waitTimer.SetCurrent(0);
                            (*message).alternatingLine = 0;
                        }
                    }
                    GUI_MSG_INPUT_COOLDOWN => {
                        (*message).inputCooldown = 1;
                    }
                    GUI_MSG_EVENT_18 => {
                        let update = current_stage_update();
                        let value28 = if update.is_null() {
                            0
                        } else {
                            (*update).value28
                        };
                        crate::GameManager::FrontEndPlayMusic(1, value28);
                        let gui = g_GuiView;
                        if !gui.is_null() {
                            let loaded = (*gui).stageUiAnm;
                            let _ = GuiCreateVariant0(loaded, 2);
                        }
                    }
                    GUI_MSG_ENEMY_NAME => {
                        let stage = *stageState.add(15);
                        let script = match stage {
                            1 => 0x0d,
                            2 => 0x10,
                            3 => 0x14,
                            4 => 0x15,
                            5 => 0x0e,
                            6 => 0x23,
                            7 => 0x1d,
                            _ => -1,
                        };
                        if script >= 0 {
                            let enemy = g_EnemyManager;
                            if !enemy.is_null() {
                                let loaded =
                                    (*enemy).effectResources[2] as *mut AnmLoadedView;
                                (*message).vmIds[GUI_MESSAGE_ENEMY_NAME].value =
                                    GuiCreateVariant0(loaded, script);
                            }
                        }
                    }
                    GUI_MSG_COMPLETE_STAGE => {
                        GuiMessageCompleteStage(message, stageState);
                    }
                    GUI_MSG_EVENT_21 => {
                        if *stageState.add(15) != 6 {
                            GameQueueScaledSoundCommand(2.0f32);
                        } else {
                            GameQueueScaledSoundCommand(8.0f32);
                        }
                    }
                    GUI_MSG_END => {
                        if crate::GameScoreState::g_GameScoreState.dialogIndex != 0 {
                            crate::GameScoreState::g_GameScoreState.dialogState = 0;
                        }
                        crate::GameScoreState::g_GameScoreState.dialogIndex = 0;
                        return -1;
                    }
                    _ => {}
                }

                (*message).currentInstruction =
                    GuiMessageInstructionNext((*message).currentInstruction);
            }

            (*message).instructionTimer.Tick();
            0
        }
    }

    // Gui.cpp: GuiMessageVmView::~GuiMessageVmView (target 0x004136C0).
    pub unsafe fn destructor(this: *mut GuiMessageVmView) {
        if this.is_null() {
            return;
        }
        let manager = g_AnmRenderManagerView;
        for slot in 0..GUI_MESSAGE_VM_COUNT {
            let id = (*this).vmIds[slot].as_id();
            if !manager.is_null() {
                (*manager).MarkVmForDeletion(id);
            }
            (*this).vmIds[slot].value = 0;
        }
    }

    // Destructor + ::operator delete pair used by Gui.cpp owners.
    pub unsafe fn delete_message(this: *mut GuiMessageVmView) {
        if this.is_null() {
            return;
        }
        Self::destructor(this);
        drop(Box::from_raw(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GuiBossGaugeValueView {
    pub value: f32,
    pub color: u32,
}

// Exact-size maintained view of the TH10 stage GUI owner.
#[repr(C)]
pub struct GuiView {
    pub ownerFlags: u32,
    pub unknown04: i32,
    pub updateCallback: *mut c_void,
    pub drawCallback: *mut c_void,
    pub displayVms0: [AnmVmView; 10],
    pub displayVms1: [AnmVmView; 10],
    pub displayVms2: [AnmVmView; 9],
    pub displayVms3: [AnmVmView; 4],
    pub displayVms4: [AnmVmView; 2],
    pub displayVms5: [AnmVmView; 7],
    pub bossPositionVm: AnmVmView,
    pub valueVmIds: [AnmVmIdView; 8],
    pub specialVmId9E14: AnmVmIdView,
    pub specialVmId9E18: AnmVmIdView,
    pub unknown9E1C: i32,
    pub unknown9E20: i32,
    pub bossGaugeVmId: AnmVmIdView,
    pub bossGaugeSegmentVmIds: [AnmVmIdView; 10],
    pub specialVmId9E50: AnmVmIdView,
    pub specialVmId9E54: AnmVmIdView,
    pub specialVmId9E58: AnmVmIdView,
    pub specialVmId9E5C: AnmVmIdView,
    pub frameTimer: AnmVmTimerView,
    pub value9E74: i32,
    pub value9E78: i32,
    pub value9E7C: i32,
    pub stageUiAnm: *mut AnmLoadedView,
    pub bossGaugeDisplayed: f32,
    pub bossGaugeTarget: f32,
    pub bossLife: i32,
    pub bossGaugeSegmentCount: i32,
    pub bossGaugeValues: [GuiBossGaugeValueView; 4],
    pub guiFlags: u32,
    pub message: *mut GuiMessageVmView,
    pub messageFile: *mut c_void,
    pub spellSeconds: i32,
    pub previousSpellSeconds: i32,
    pub frontAnm: *mut AnmLoadedView,
    pub endingCounter: i32,
}

impl GuiView {
    // Zeroed storage matching the memset in the Gui.cpp constructor.
    pub fn zeroed() -> Self {
        unsafe { core::mem::MaybeUninit::<GuiView>::zeroed().assume_init() }
    }

    // Gui.cpp: GuiView::GuiView (target 0x00413810).
    pub unsafe fn construct_at(this: *mut GuiView) {
        core::ptr::write_bytes(this, 0, 1);
        (*this).ownerFlags |= 2;
        g_GuiView = this;
    }

    // Gui.cpp: GuiView::Initialize (target 0x00413980).
    pub fn Initialize(&mut self) -> i32 {
        unsafe {
            let this = self as *mut GuiView;
            let manager = g_AnmRenderManagerView;
            if manager.is_null() {
                return GuiLoadDataFailed();
            }
            let front = (*manager).PreloadAnm(6, "front.anm");
            (*this).frontAnm = front;
            if front.is_null() {
                return GuiLoadDataFailed();
            }
            if (*this).LoadData() != 0 {
                return -1;
            }
            let task = crate::Chain::Chain::AllocElem(Some(GuiUpdateCallback));
            (*task).flags &= !2u32;
            let chain = crate::Chain::g_Chain;
            (*task).arg = this as *mut c_void;
            if !chain.is_null() {
                (*chain).AddToCalcChain(task, 0x18);
            }
            (*this).updateCallback = task as *mut c_void;

            let task = crate::Chain::Chain::AllocElem(Some(
                crate::GuiDraw::GuiDrawCallback,
            ));
            (*task).flags &= !2u32;
            let chain = crate::Chain::g_Chain;
            (*task).arg = this as *mut c_void;
            if !chain.is_null() {
                (*chain).AddToDrawChain(task, 0x2b);
            }
            (*this).drawCallback = task as *mut c_void;
            0
        }
    }

    // Gui.cpp: GuiView::LoadData (target 0x00413A20).
    pub fn LoadData(&mut self) -> i32 {
        unsafe {
            let this = self as *mut GuiView;
            let manager = g_AnmRenderManagerView;
            let route = current_stage_update();
            if manager.is_null() || route.is_null() {
                return GuiLoadDataFailed();
            }
            let stageUiPath = cstr_to_str((*route).stageUiFilePtr());
            let loaded = (*manager).PreloadAnm(28, stageUiPath);
            (*this).stageUiAnm = loaded;
            if loaded.is_null() {
                return GuiLoadDataFailed();
            }
            if !g_GuiRetainedMessageFile491BE8.is_null() {
                (*this).messageFile = g_GuiRetainedMessageFile491BE8;
                g_GuiRetainedMessageFile491BE8 = null_mut();
            } else {
                // Original reads g_GameStageState + 0x28 == history.statisticsGroupA.
                let rawIndex = crate::GameScoreState::g_GameScoreState
                    .history
                    .statisticsGroupA;
                let index = if rawIndex >= 0 && rawIndex < 2 {
                    rawIndex as usize
                } else {
                    0
                };
                let filename = (*route).messageFilePtr(index);
                GuiPublishStageFilePath(filename);
                let path = {
                    let bytes = &crate::StageLifecycle::g_StageFilePath;
                    let len = bytes
                        .iter()
                        .position(|&b| b == 0)
                        .unwrap_or(bytes.len());
                    core::str::from_utf8(&bytes[..len]).unwrap_or("")
                };
                match crate::FileSystem::OpenFile(path, None, 0) {
                    Some(data) => {
                        (*this).messageFile = GuiStoreMessageFile(data);
                    }
                    None => {
                        (*this).messageFile = null_mut();
                        return GuiLoadDataFailed();
                    }
                }
            }
            if ((*this).frameTimer.flags & 1) == 0 {
                (*this).frameTimer.current = 0;
                (*this).frameTimer.previous = -999999;
                (*this).frameTimer.subframe = 0.0f32;
                (*this).frameTimer.scale =
                    core::ptr::addr_of_mut!(g_AnmGameSpeed);
                (*this).frameTimer.flags |= 1;
            }
            (*this).frameTimer.current = 0;
            (*this).frameTimer.subframe = 0.0f32;
            (*this).frameTimer.previous = -1;
            (*this).value9E78 = (*core::ptr::addr_of!(g_GameScoreState)).score;
            (*this).spellSeconds = -1;
            (*this).previousSpellSeconds = -1;
            0
        }
    }

    // Gui.cpp: GuiView::SetLivesDisplayCount
    pub fn SetLivesDisplayCount(&mut self, count: i32) {
        unsafe {
            GuiSetLivesDisplayCount(self as *mut GuiView, count);
        }
    }

    // Gui.cpp: GuiView::UpdateStageElements (target 0x00414900).
    pub fn UpdateStageElements(gui: *mut GuiView) -> i32 {
        unsafe {
            if ((*gui).guiFlags & 0x10) != 0 {
                // Native i386 modulo-32-bit increment before signed comparison.
                (*gui).endingCounter =
                    ((*gui).endingCounter as u32).wrapping_add(1) as i32;
                if (*gui).endingCounter >= 120 {
                    crate::Main::g_MainSupervisorView.nextGameMode = if (g_GuiSupervisorFlags & 0x1000) != 0 {
                        2
                    } else {
                        14
                    };
                }
            }

            let mut i: usize = 0;
            while i < 9 {
                AnmRenderManagerView::ExecuteScript(
                    &mut (*gui).displayVms2[i] as *mut AnmVmView,
                );
                i += 1;
            }
            i = 0;
            while i < 4 {
                AnmRenderManagerView::ExecuteScript(
                    &mut (*gui).displayVms3[i] as *mut AnmVmView,
                );
                i += 1;
            }
            i = 0;
            while i < 2 {
                AnmRenderManagerView::ExecuteScript(
                    &mut (*gui).displayVms4[i] as *mut AnmVmView,
                );
                i += 1;
            }

            let player = GuiPlayer();
            if ((*gui).guiFlags & 1) == 0 {
                if !player.is_null()
                    && (*player).drawPosition.y > 416.0f32
                    && (*player).drawPosition.x < -128.0f32
                {
                    for j in 0..7 {
                        (*gui).displayVms5[j].pendingInterrupt = 3;
                    }
                    (*gui).guiFlags |= 1;
                }
            } else if !player.is_null()
                && ((*player).drawPosition.y < 400.0f32
                    || (*player).drawPosition.x > -112.0f32)
            {
                for j in 0..7 {
                    (*gui).displayVms5[j].pendingInterrupt = 2;
                }
                (*gui).guiFlags &= !1u32;
            }

            // The target latches the counter before executing the first panel VM.
            let mut value = crate::GameScoreState::g_GameScoreState.faith;
            let mut divisor: i32 = 10000;
            AnmRenderManagerView::ExecuteScript(
                &mut (*gui).displayVms5[0] as *mut AnmVmView,
            );
            i = 1;
            while i < 6 {
                let digit = value / divisor;
                value %= divisor;
                let front = (*gui).frontAnm;
                if !front.is_null() {
                    (*front).SetSprite(
                        &mut (*gui).displayVms5[i] as *mut AnmVmView,
                        digit + 0x1e,
                    );
                }
                divisor /= 10;
                AnmRenderManagerView::ExecuteScript(
                    &mut (*gui).displayVms5[i] as *mut AnmVmView,
                );
                i += 1;
            }
            AnmRenderManagerView::ExecuteScript(
                &mut (*gui).displayVms5[6] as *mut AnmVmView,
            );

            // HUD boss-gauge phase begin: target 0x00414ACF-0x0041513B.
            let boss = if g_EnemyManager.is_null() {
                null_mut()
            } else {
                (*g_EnemyManager).specialEnemySlots[0]
            };
            if !boss.is_null() && (*gui).message.is_null() {
                let bossLife = (*boss).runtime.life;
                (*gui).bossLife = bossLife;
                (*gui).bossGaugeTarget = bossLife as f32
                    / (*boss).runtime.lifeGaugeReference as f32;
                if (*gui).bossGaugeDisplayed < (*gui).bossGaugeTarget {
                    (*gui).bossGaugeDisplayed += 0.025f32;
                }
                if (*gui).bossGaugeDisplayed > (*gui).bossGaugeTarget {
                    (*gui).bossGaugeDisplayed = (*gui).bossGaugeTarget;
                }

                if ((*gui).guiFlags & 8) != 0 {
                    if !player.is_null()
                        && ((*player).drawPosition.y >= 80.0f32
                            || (*player).drawPosition.x > 0.0f32)
                    {
                        let mut segment: i32 = 0;
                        while segment < (*gui).bossGaugeSegmentCount {
                            let id = (*gui).bossGaugeSegmentVmIds
                                [segment as usize]
                                .value;
                            if id != 0 {
                                GuiSetVmInterruptById(id, 2);
                            }
                            segment += 1;
                        }
                        let id = (*gui).bossGaugeVmId.value;
                        if id != 0 {
                            GuiSetVmInterruptById(id, 2);
                        }
                        (*gui).guiFlags &= !8u32;
                    }
                } else if !player.is_null()
                    && (*player).drawPosition.y <= 64.0f32
                    && (*player).drawPosition.x < -64.0f32
                {
                    let mut segment: i32 = 0;
                    while segment < (*gui).bossGaugeSegmentCount {
                        let id =
                            (*gui).bossGaugeSegmentVmIds[segment as usize].value;
                        if id != 0 {
                            GuiSetVmInterruptById(id, 3);
                        }
                        segment += 1;
                    }
                    let id = (*gui).bossGaugeVmId.value;
                    if id != 0 {
                        GuiSetVmInterruptById(id, 3);
                    }
                    (*gui).guiFlags |= 8;
                }

                if (*gui).bossGaugeVmId.value == 0 {
                    let mut createBossGauge = true;
                    let mut script: i32 = 0x85;
                    match crate::GameScoreState::g_GameScoreState.selectedStage {
                        1 => {
                            if crate::GameScoreState::g_GameScoreState.dialogIndex >= 0x18 {
                                script = 0x86;
                            }
                        }
                        2 => {
                            if crate::GameScoreState::g_GameScoreState.dialogIndex < 0x18 {
                                createBossGauge = false;
                            } else {
                                script = 0x87;
                            }
                        }
                        3 => {
                            if crate::GameScoreState::g_GameScoreState.dialogIndex < 0x18 {
                                createBossGauge = false;
                            } else {
                                script = 0x88;
                            }
                        }
                        4 => {
                            script = if crate::GameScoreState::g_GameScoreState.dialogIndex >= 0x18 {
                                0x8a
                            } else {
                                0x89
                            };
                        }
                        5 => {
                            script = 0x8b;
                        }
                        6 => {
                            script = 0x8c;
                        }
                        7 => {
                            script = if crate::GameScoreState::g_GameScoreState.dialogIndex >= 0x18 {
                                0x8d
                            } else {
                                0x8c
                            };
                        }
                        _ => {}
                    }
                    if createBossGauge {
                        let vm = GuiAllocatePrimaryVm(gui, script);
                        if !vm.is_null() {
                            (*gui).bossGaugeVmId.value = (*vm).id;
                        }
                    }
                }

                let mut segment: usize = 0;
                while segment < 10 {
                    if (segment as i32) < (*gui).bossGaugeSegmentCount {
                        if (*gui).bossGaugeSegmentVmIds[segment].value == 0 {
                            let vm = GuiAllocatePrimaryVm(
                                gui,
                                segment as i32 + 0x5b,
                            );
                            if !vm.is_null() {
                                (*gui).bossGaugeSegmentVmIds[segment].value =
                                    (*vm).id;
                            }
                        }
                    } else {
                        let id = (*gui).bossGaugeSegmentVmIds[segment].value;
                        if id != 0 {
                            GuiSetVmInterruptById(id, 1);
                        }
                        (*gui).bossGaugeSegmentVmIds[segment].value = 0;
                    }
                    segment += 1;
                }
            } else {
                let id = (*gui).bossGaugeVmId.value;
                if id != 0 {
                    GuiSetVmInterruptById(id, 1);
                    (*gui).bossGaugeVmId.value = 0;
                }
                (*gui).bossGaugeDisplayed = 0.0f32;
                for v in 0..4 {
                    (*gui).bossGaugeValues[v].value = 0.0f32;
                }
            }
            // HUD boss-gauge phase end.

            // HUD message phase begin: target 0x0041513C-0x00415499.
            if !(*gui).message.is_null() {
                let message = (*gui).message;
                if GuiMessageVmView::Run(message) == 0 {
                    let timer = &mut (*message).lifetimeTimer;
                    let scalePtr = timer.scale;
                    timer.previous = timer.current;
                    let scale = if scalePtr.is_null() {
                        1.0f32
                    } else {
                        *scalePtr
                    };
                    if scale > 0.99f32 && scale < 1.01f32 {
                        timer.current =
                            (timer.current as u32).wrapping_add(1) as i32;
                        timer.subframe += 1.0f32;
                    } else {
                        let step = scale;
                        timer.subframe = step + timer.subframe;
                        timer.current = timer.subframe as i32;
                    }
                } else {
                    let finishedMessage = (*gui).message;
                    if !finishedMessage.is_null() {
                        let manager = g_AnmRenderManagerView;
                        for slot in 0..GUI_MESSAGE_VM_COUNT {
                            let id = (*finishedMessage).vmIds[slot].as_id_ptr();
                            ReleaseGuiVm(id, manager);
                        }
                        drop(Box::from_raw(finishedMessage));
                    }
                    (*gui).message = null_mut();
                }
            }
            // HUD message phase end.

            // HUD spell-countdown and boss-marker phase begin.
            let mut manager = g_EnemyManager;
            if !manager.is_null() {
                if (*gui).spellSeconds >= 0
                    && !(*manager).specialEnemySlots[0].is_null()
                    && (*gui).message.is_null()
                {
                    if (*gui).spellSeconds < (*gui).previousSpellSeconds {
                        if (*gui).spellSeconds <= 5 {
                            (*gui).displayVms4[0].pendingInterrupt = 9;
                            (*gui).displayVms4[1].pendingInterrupt = 9;
                            let sound = core::ptr::addr_of_mut!(
                                crate::Main::g_MainSoundOwner
                            ) as *mut EnemySoundQueueView;
                            (*sound).QueueSoundSample(0x24, 0);
                        } else if (*gui).spellSeconds <= 10 {
                            (*gui).displayVms4[0].pendingInterrupt = 8;
                            (*gui).displayVms4[1].pendingInterrupt = 8;
                            let sound = core::ptr::addr_of_mut!(
                                crate::Main::g_MainSoundOwner
                            ) as *mut EnemySoundQueueView;
                            (*sound).QueueSoundSample(0x1b, 0);
                        }
                    } else if (*gui).spellSeconds > (*gui).previousSpellSeconds {
                        (*gui).displayVms4[0].pendingInterrupt = 7;
                        (*gui).displayVms4[1].pendingInterrupt = 7;
                    }
                    if (*gui).spellSeconds != (*gui).previousSpellSeconds {
                        let front = (*gui).frontAnm;
                        if !front.is_null() {
                            (*front).SetSprite(
                                &mut (*gui).displayVms4[0] as *mut AnmVmView,
                                (*gui).spellSeconds / 10 + 8,
                            );
                            (*front).SetSprite(
                                &mut (*gui).displayVms4[1] as *mut AnmVmView,
                                (*gui).spellSeconds % 10 + 8,
                            );
                        }
                    }
                    manager = g_EnemyManager;
                    (*gui).previousSpellSeconds = (*gui).spellSeconds;
                }

                let boss = if manager.is_null() {
                    null_mut()
                } else {
                    (*manager).specialEnemySlots[0]
                };
                if !boss.is_null()
                    && ((!((*boss).runtime.flags >> 4)) & 1u32) != 0
                    && ((!(*boss).runtime.flags) & 1u32) != 0
                {
                    let ownerFlag = if g_GuiGameOwner.is_null() {
                        0
                    } else {
                        (*g_GuiGameOwner).flags378C & 1
                    };
                    let phase = ((*gui).guiFlags >> 1) & 3;
                    if ownerFlag != 0 {
                        match phase {
                            0 => {
                                if (*boss).runtime.lifeToNextCallback < 2000 {
                                    (*gui).bossPositionVm.pendingInterrupt = 7;
                                    (*gui).guiFlags =
                                        ((*gui).guiFlags & !4u32) | 2;
                                }
                            }
                            1 => {
                                if (*boss).runtime.lifeToNextCallback < 1000 {
                                    (*gui).bossPositionVm.pendingInterrupt = 8;
                                    (*gui).guiFlags =
                                        ((*gui).guiFlags & !2u32) | 4;
                                }
                            }
                            2 => {
                                if (*boss).runtime.lifeToNextCallback < 400 {
                                    (*gui).bossPositionVm.pendingInterrupt = 9;
                                    (*gui).guiFlags |= 6;
                                }
                            }
                            3 => {
                                if (*boss).runtime.lifeToNextCallback > 400 {
                                    (*gui).bossPositionVm.pendingInterrupt = 10;
                                    (*gui).guiFlags &= !6u32;
                                }
                            }
                            _ => {}
                        }
                    } else {
                        match phase {
                            0 => {
                                if (*boss).runtime.lifeToNextCallback < 700 {
                                    (*gui).bossPositionVm.pendingInterrupt = 7;
                                    (*gui).guiFlags =
                                        ((*gui).guiFlags & !4u32) | 2;
                                }
                            }
                            1 => {
                                if (*boss).runtime.lifeToNextCallback < 400 {
                                    (*gui).bossPositionVm.pendingInterrupt = 8;
                                    (*gui).guiFlags =
                                        ((*gui).guiFlags & !2u32) | 4;
                                }
                            }
                            2 => {
                                if (*boss).runtime.lifeToNextCallback < 200 {
                                    (*gui).bossPositionVm.pendingInterrupt = 9;
                                    (*gui).guiFlags |= 6;
                                }
                            }
                            3 => {
                                if (*boss).runtime.lifeToNextCallback > 200 {
                                    (*gui).bossPositionVm.pendingInterrupt = 10;
                                    (*gui).guiFlags &= !6u32;
                                }
                            }
                            _ => {}
                        }
                    }

                    AnmRenderManagerView::ExecuteScript(
                        &mut (*gui).bossPositionVm as *mut AnmVmView,
                    );
                    (*gui).bossPositionVm.positionOffset.x =
                        (*boss).runtime.worldMotion.position.x + 224.0f32;
                    (*gui).bossPositionVm.positionOffset.y = 480.0f32;
                    let distance = if player.is_null() {
                        64.0f32
                    } else {
                        (((*boss).runtime.worldMotion.position.x as f64)
                            - ((*player).drawPosition.x as f64))
                            .abs() as f32
                    };
                    if distance >= 64.0f32 {
                        (*gui).bossPositionVm.primaryColor.set_alpha(0xff);
                    } else {
                        let alpha =
                            64i32 - ((distance * -2.984375f32) as i32);
                        (*gui).bossPositionVm.primaryColor.set_alpha(alpha as u8);
                    }
                    let bossX = (*boss).runtime.worldMotion.position.x;
                    if bossX < -192.0f32 || bossX > 192.0f32 {
                        (*gui).bossPositionVm.primaryColor.set_alpha(0);
                    }
                }
            }
            // HUD spell-countdown and boss-marker phase end.

            {
                let timer = &mut (*gui).frameTimer;
                let scalePtr = timer.scale;
                timer.previous = timer.current;
                let scale = if scalePtr.is_null() {
                    1.0f32
                } else {
                    *scalePtr
                };
                if scale > 0.99f32 && scale < 1.01f32 {
                    timer.current =
                        (timer.current as u32).wrapping_add(1) as i32;
                    timer.subframe += 1.0f32;
                } else {
                    let step = scale;
                    timer.subframe = step + timer.subframe;
                    timer.current = timer.subframe as i32;
                }
            }
            1
        }
    }

    // Gui.cpp: GuiView::~GuiView (target 0x004145F0).
    pub unsafe fn destructor(this: *mut GuiView) {
        if this.is_null() {
            return;
        }
        GuiCleanupResources(this);

        let mut element = (*this).updateCallback as *mut ChainElem;
        if !element.is_null() {
            let chain = crate::Chain::g_Chain;
            if !chain.is_null() {
                let supervisor = core::ptr::addr_of_mut!(
                    crate::Main::g_MainSupervisorView
                );
                crate::Platform::EnterCriticalSection(
                    &mut (*supervisor).criticalSections[0],
                );
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
                (*chain).UnregisterElem(element);
                crate::Platform::LeaveCriticalSection(
                    &mut (*supervisor).criticalSections[0],
                );
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
            }
        }
        element = (*this).drawCallback as *mut ChainElem;
        if !element.is_null() {
            let chain = crate::Chain::g_Chain;
            if !chain.is_null() {
                let supervisor = core::ptr::addr_of_mut!(
                    crate::Main::g_MainSupervisorView
                );
                crate::Platform::EnterCriticalSection(
                    &mut (*supervisor).criticalSections[0],
                );
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_add(1);
                (*chain).UnregisterElem(element);
                crate::Platform::LeaveCriticalSection(
                    &mut (*supervisor).criticalSections[0],
                );
                (*supervisor).criticalSectionLockCounts[0] =
                    (*supervisor).criticalSectionLockCounts[0].wrapping_sub(1);
            }
        }

        let manager = g_AnmRenderManagerView;
        (*this).updateCallback = null_mut();
        if !manager.is_null() {
            (*manager).MarkVmForDeletion((*this).specialVmId9E50);
        }
        (*this).specialVmId9E50.value = 0;
        for slot in 0..8usize {
            let id = &mut (*this).valueVmIds[slot] as *mut AnmVmIdView;
            ReleaseGuiVm(id, manager);
        }
        if !manager.is_null() {
            (*manager).MarkLoadedVmsForDeletion((*this).frontAnm);
        }
        if g_GuiView == this {
            g_GuiView = null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// Gui.cpp: local views / constants
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct GuiGameOwnerView {
    pub unknown000: [u8; 0x378c],
    pub flags378C: u32,
}

#[repr(C)]
pub struct GuiResetSessionView {
    pub unknown000: [u8; 0x5c],
    pub value5C: i32,
}

#[repr(C)]
pub struct GuiResetCallbackView {
    pub unknown000: u32,
    pub flags: u32,
}

// C++ Gui.cpp view over the 32-bit stage record (messageFiles at +0x18,
// stageUiFile at +0x20). Kept for reference only: LoadData now reads the
// typed GameStageUpdateView helpers, which are correct on 32- and 64-bit.
#[repr(C)]
pub struct GuiStageRouteView {
    pub unknown000: [u8; 0x18],
    pub messageFiles: [*const u8; 2],
    pub stageUiFile: *const u8,
}

// Gui.cpp: GuiSetLivesDisplayCount (target 0x00413790-0x004137DC).
pub unsafe fn GuiSetLivesDisplayCount(gui: *mut GuiView, count: i32) {
    let base = (*gui).displayVms2.as_mut_ptr();
    let mut i: i32 = 0;
    while i < count {
        // The target does not clamp count to the nine-element array.
        (*base.add(i as usize)).flags35C |= 2;
        i += 1;
    }
    while i < 9 {
        (*base.add(i as usize)).flags35C &= !2u32;
        i += 1;
    }
}

// Gui.cpp: GuiSetLivesDisplayCountMember
pub unsafe fn GuiSetLivesDisplayCountMember(gui: *mut GuiView, count: i32) {
    (*gui).SetLivesDisplayCount(count);
}

// The shown and hidden spans advance through native flag-word addresses.
unsafe fn ResetLifeIcons(gui: *mut GuiView, count: i32) {
    let base = (*gui).displayVms2.as_mut_ptr();
    let mut i: i32 = 0;
    while i < count {
        (*base.add(i as usize)).flags35C |= 2;
        i += 1;
    }
    while i < 9 {
        (*base.add(i as usize)).flags35C &= !2u32;
        i += 1;
    }
}

unsafe fn GuiDeleteVm(id: *mut AnmVmIdView) {
    if (*id).value != 0 {
        let manager = g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).MarkVmForDeletion(*id);
        }
    }
    (*id).value = 0;
}

unsafe fn GuiResolveVm(id: *mut AnmVmIdView) -> *mut AnmVmView {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        (*id).value = 0;
        return null_mut();
    }
    let vm = (*manager).FindVm(*id);
    if vm.is_null() {
        (*id).value = 0;
    }
    vm
}

// Keep original anonymous-namespace helpers available under C++ names.
#[allow(dead_code)]
unsafe fn DeleteVm(id: *mut AnmVmIdView) {
    GuiDeleteVm(id);
}

#[allow(dead_code)]
unsafe fn ResolveVm(id: *mut AnmVmIdView) -> *mut AnmVmView {
    GuiResolveVm(id)
}

// ---------------------------------------------------------------------------
// Gui.cpp helpers: stage state, message drawing, message sprites, lifecycle
// ---------------------------------------------------------------------------

// Serialized persistent message-file storage. The C++ code keeps a raw
// pointer and frees it with free(); Vec-backed storage keeps pointer identity
// stable and frees through the same pointer key.
static mut g_GuiMessageFileStorage: Vec<(usize, Vec<u8>)> = Vec::new();

unsafe fn GuiStoreMessageFile(data: Vec<u8>) -> *mut c_void {
    let ptr = data.as_ptr() as *mut c_void;
    g_GuiMessageFileStorage.push((ptr as usize, data));
    ptr
}

unsafe fn GuiFreeMessageFile(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    let key = ptr as usize;
    if let Some(index) = g_GuiMessageFileStorage
        .iter()
        .position(|(candidate, _)| *candidate == key)
    {
        g_GuiMessageFileStorage.remove(index);
    }
}

// g_GameStageState aliases g_GameScoreState in ProductData.asm (0x474C40).
// The port's GameScoreState module is the shared owner used by gameplay and
// replay; GameManager.rs still holds a separate duplicate for later
// consolidation.
unsafe fn GuiStageStatePtr() -> *const i32 {
    core::ptr::addr_of!(g_GameScoreState) as *const i32
}

// Per character/shot/difficulty stage-clear counter in persistent score data.
unsafe fn GuiStageClearCount(stageState: *const i32) -> *mut i32 {
    let stageSlot = (*stageState.add(11) as u32)
        .wrapping_add((*stageState.add(10) as u32).wrapping_mul(3));
    let offset = stageSlot
        .wrapping_mul(0x437c)
        .wrapping_add((crate::ReplayManager::g_ReplayDifficulty as u32).wrapping_mul(4))
        .wrapping_add(0x4d0);
    (g_GuiPersistentData as usize).wrapping_add(offset as usize) as *mut i32
}

unsafe fn GuiMessageSpriteCommandOperand(
    instruction: *const GuiMessageInstructionView,
) -> i32 {
    let cmd = instruction as *const GuiMessageSpriteCommandView;
    core::ptr::read_unaligned(core::ptr::addr_of!((*cmd).operand))
}

// The dialogue side selects a real twelve-byte text-position record.
unsafe fn GuiMessageSideTextPosition(
    message: *const GuiMessageVmView,
) -> *const AnmFloat3View {
    let offset = ((*message).activeSide as u32)
        .wrapping_mul(core::mem::size_of::<AnmFloat3View>() as u32);
    let base = core::ptr::addr_of!((*message).textPositions[0]) as usize;
    base.wrapping_add(offset as usize) as *const AnmFloat3View
}

unsafe fn GuiMessageTextColor(message: *const GuiMessageVmView) -> u32 {
    let index = (*message).activeSide as u32 as usize;
    *(*message).textColors.as_ptr().wrapping_add(index)
}

// DrawTextLeft equivalent that preserves raw Shift-JIS bytes (the Rust
// AnmRenderManagerView::DrawTextLeft helper takes a UTF-8 &str).
unsafe fn GuiDrawMessageTextLeft(
    manager: *mut AnmRenderManagerView,
    vm: *mut AnmVmView,
    color: u32,
    text: *const u8,
) {
    if manager.is_null() || vm.is_null() {
        return;
    }
    let sprite = (*vm).loadedSprite;
    if sprite.is_null() {
        return;
    }
    let textGlyphWidth = (*vm).glyphWidth as i32;
    (*manager).DrawTextInner(
        (*sprite).texture,
        sprite,
        0,
        textGlyphWidth,
        color,
        text,
        (((*vm).textFlags360 >> 1) & 1) as i32,
    );
    (*vm).flags35C |= 1u32;
}

unsafe fn DrawGuiMessageTextLine(
    message: *mut GuiMessageVmView,
    textLineId: *mut AnmVmIdView,
) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let line = (*manager).FindVm(*textLineId);
    if line.is_null() {
        (*textLineId).value = 0;
    }
    let text = crate::GuiMessageLeaves::Fn00417010(GuiMessageInstructionPayload(
        (*message).currentInstruction,
    ));
    let color = GuiMessageTextColor(message);
    GuiDrawMessageTextLeft(manager, line, color, text);
    crate::Player::PlayerSetShotVmInterrupt2(
        &mut (*textLineId).value as *mut i32 as *mut u32,
    );
}

unsafe fn GuiDrawMessageLiteralLine(
    message: *mut GuiMessageVmView,
    slot: usize,
    text: *const u8,
) {
    let manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let id = &mut (*message).vmIds[slot];
    let line = (*manager).FindVm(id.as_id());
    if line.is_null() {
        id.value = 0;
    }
    let color = GuiMessageTextColor(message);
    GuiDrawMessageTextLeft(manager, line, color, text);
}

unsafe fn GuiDrawMessageDecodedLine(message: *mut GuiMessageVmView, slot: usize) {
    let mut manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let id = &mut (*message).vmIds[slot];
    let line = (*manager).FindVm(id.as_id());
    if line.is_null() {
        id.value = 0;
    }
    let text = crate::GuiMessageLeaves::Fn00417010(GuiMessageInstructionPayload(
        (*message).currentInstruction,
    ));
    manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return;
    }
    let color = GuiMessageTextColor(message);
    GuiDrawMessageTextLeft(manager, line, color, text);
}

unsafe fn GuiCreateVariant0(loaded: *mut AnmLoadedView, script: i32) -> i32 {
    if loaded.is_null() {
        return 0;
    }
    (*loaded)
        .CreateVmVariant0(script, GUI_VM_RENDER_LAYER)
        .value
}

unsafe fn GuiPlayer() -> *mut crate::Player::Player {
    crate::BulletManager::g_Player as *mut crate::Player::Player
}

unsafe fn GuiMessageEnemyPortraitSprites(
    message: *mut GuiMessageVmView,
    instruction: *const GuiMessageInstructionView,
) {
    let stageState = GuiStageStatePtr();
    let character = *stageState.add(10);
    if character != 0 && character != 1 {
        return;
    }
    let stage = *stageState.add(15);
    let (script1, off1, script2, off2): (i32, u32, i32, u32) = match stage {
        1 => (0x18, 0x0f, 0x1b, 0x17),
        2 => (0x18, 0x15, 0x1b, 0x1e),
        3 => (0x18, 0x22, 0x1b, 0x2b),
        4 => (0x18, 0x25, 0x1b, 0x2e),
        5 => (0x18, 0x16, 0x1b, 0x1f),
        6 => (0x1c, 0x30, 0x1f, 0x39),
        7 => {
            if (*message).messageIndex < 1 {
                (0x21, 0x44, 0x24, 0x4d)
            } else {
                (0x18, 0x2e, 0x1b, 0x37)
            }
        }
        _ => return,
    };
    let enemy = g_EnemyManager;
    if enemy.is_null() {
        return;
    }
    let operand = GuiMessageSpriteCommandOperand(instruction) as u32;
    let resource1 = (*enemy).effectResources[2] as *mut AnmLoadedView;
    let id1 = ResultMenuFindScript(
        (*message).vmIds[GUI_MESSAGE_ENEMY_PORTRAIT].as_id_ptr(),
        script1,
    );
    id1.SetSpriteWithAnm(resource1, operand.wrapping_add(off1) as i32);
    let resource2 = (*enemy).stageAnimationAnm();
    let id2 = ResultMenuFindScript(
        (*message).vmIds[GUI_MESSAGE_ENEMY_PORTRAIT].as_id_ptr(),
        script2,
    );
    id2.SetSpriteWithAnm(resource2, operand.wrapping_add(off2) as i32);
}

unsafe fn GuiMessageCompleteStage(
    _message: *mut GuiMessageVmView,
    stageState: *const i32,
) {
    let difficulty = crate::ReplayManager::g_ReplayDifficulty;
    if difficulty != 4 {
        let profile = g_GuiPersistentData;
        if !profile.is_null() {
            let shot = (*stageState.add(11) as u32)
                .wrapping_add((*stageState.add(10) as u32).wrapping_mul(3));
            let slot = (*stageState.add(15) as u32)
                .wrapping_add((difficulty as u32).wrapping_mul(6))
                .wrapping_mul(8);
            let off1 = shot
                .wrapping_mul(0x437c)
                .wrapping_add(0x4e1)
                .wrapping_add(slot);
            let off2 = shot
                .wrapping_mul(0x437c)
                .wrapping_add(0x4e0)
                .wrapping_add(slot);
            *((profile as usize).wrapping_add(off1 as usize) as *mut u8) = 1;
            *((profile as usize).wrapping_add(off2 as usize) as *mut u8) = 1;
        }
    }
    if (g_GuiGameFlags & 0x10) != 0 {
        GameCompleteStageTransition(g_GameOwner477830 as *mut c_void);
        return;
    }
    let stage = *stageState.add(15);
    let scoreState = core::ptr::addr_of_mut!(g_GameScoreState);
    let guiScore = core::ptr::addr_of_mut!(crate::GuiScore::g_GuiScore);
    let replay = g_ReplayManager;
    let replayMode = if replay.is_null() { 0 } else { (*replay).mode };
    if stage == 6 {
        if !g_GuiView.is_null() {
            (*g_GuiView).guiFlags |= 0x20;
        }
        (*guiScore).Add(((*scoreState).faith as u32).wrapping_mul(1000) as i32);
        let power = crate::GameScoreState::g_GameScoreState.power as i32 as u32;
        let powerLevel = crate::GameScoreState::g_GameScoreState.history.selection.unknown030 as u32;
        match difficulty {
            0 => {
                (*guiScore).Add(powerLevel.wrapping_mul(20_000_000) as i32);
                (*guiScore).Add(power.wrapping_mul(100_000) as i32);
            }
            1 => {
                (*guiScore).Add(powerLevel.wrapping_mul(25_000_000) as i32);
                (*guiScore).Add(power.wrapping_mul(100_000) as i32);
            }
            2 => {
                (*guiScore).Add(powerLevel.wrapping_mul(35_000_000) as i32);
                (*guiScore).Add(power.wrapping_mul(200_000) as i32);
            }
            3 => {
                (*guiScore).Add(powerLevel.wrapping_mul(40_000_000) as i32);
                (*guiScore).Add(power.wrapping_mul(300_000) as i32);
            }
            4 => {
                (*guiScore).Add(powerLevel.wrapping_mul(40_000_000) as i32);
                (*guiScore).Add(power.wrapping_mul(400_000) as i32);
            }
            _ => {}
        }
        if replayMode != 1 {
            crate::TransitionEffect::StageCreateTransitionEffect(
                0x31, 5, 120, 0, 0, 0,
            );
            let gui = g_GuiView;
            if !gui.is_null() {
                (*gui).endingCounter = 0;
                (*gui).guiFlags |= 0x10;
            }
            let count = GuiStageClearCount(stageState);
            if !count.is_null() && *count < 99999 {
                *count += 1;
            }
        } else {
            (*core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView))
                .SetNextGameMode(4);
        }
    } else if stage == 7 {
        if !g_GuiView.is_null() {
            (*g_GuiView).guiFlags |= 0x20;
        }
        (*guiScore).Add(((*scoreState).faith as u32).wrapping_mul(1000) as i32);
        (*guiScore).Add((crate::GameScoreState::g_GameScoreState.history.selection.unknown030 as u32).wrapping_mul(40_000_000) as i32);
        (*guiScore).Add(
            (crate::GameScoreState::g_GameScoreState.power as i32 as u32).wrapping_mul(400_000) as i32,
        );
        if replayMode != 1 {
            GameCompleteStageTransition(g_GameOwner477830 as *mut c_void);
            let count = GuiStageClearCount(stageState);
            if !count.is_null() && *count < 99999 {
                *count += 1;
            }
        } else {
            (*core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView))
                .SetNextGameMode(4);
        }
    } else {
        let gui = g_GuiView;
        if !gui.is_null() {
            let id = &mut (*gui).specialVmId9E14 as *mut AnmVmIdView;
            let manager = g_AnmRenderManagerView;
            if !manager.is_null() {
                (*manager).MarkVmForDeletion(*id);
            }
            (*id).value = 0;
            let front = (*gui).frontAnm;
            if !front.is_null() {
                (*id).value =
                    (*front).CreateVmVariant0(0x4c, GUI_VM_RENDER_LAYER).value;
            }
        }
        (*core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView))
            .SetNextGameMode(0x0b);
        GuiPublishNextStageRoute();
    }
}

// GuiMessageLeaves.cpp: th10::leaf::Fn004175E0. The original leaf increments
// the stage word at g_GameStageState + 0x3c (capped at 7) and publishes
// `route_base + stage * 0x30` into the shared 0x477848 route slot. It used to
// point at GuiMessageLeaves' local placeholder table; publish the real record
// from g_ScriptViewerRouteDescriptor instead.
unsafe fn GuiPublishNextStageRoute() {
    let state = &mut crate::GameScoreState::g_GameScoreState;
    if crate::GameScoreState::g_GameScoreState.selectedStage < 7 {
        crate::GameScoreState::g_GameScoreState.selectedStage = crate::GameScoreState::g_GameScoreState.selectedStage.wrapping_add(1);
    }
    let record = crate::GameStageDescriptor::stage_route_record_ptr(
        crate::GameScoreState::g_GameScoreState.selectedStage as usize,
    );
    g_ScriptViewerStageRoute = record as *mut c_void;
}

// ---------------------------------------------------------------------------
// Gui.cpp: lifecycle helpers
// ---------------------------------------------------------------------------

unsafe fn GuiLoadDataFailed() -> i32 {
    (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
        .Log("データが壊れています\r\n");
    -1
}

unsafe fn cstr_len(ptr: *const u8) -> usize {
    if ptr.is_null() {
        return 0;
    }
    let mut len = 0usize;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    len
}

unsafe fn cstr_to_str<'a>(ptr: *const u8) -> &'a str {
    if ptr.is_null() {
        return "";
    }
    let len = cstr_len(ptr);
    let bytes = core::slice::from_raw_parts(ptr, len);
    core::str::from_utf8(bytes).unwrap_or("")
}

// g_StageFilePath[0] = '\0'; strcat(g_StageFilePath, filename);
unsafe fn GuiPublishStageFilePath(filename: *const u8) {
    let file = &mut crate::StageLifecycle::g_StageFilePath;
    file[0] = 0;
    if filename.is_null() {
        return;
    }
    let len = cstr_len(filename);
    let cap = file.len() - 1;
    let n = len.min(cap);
    file[..n].copy_from_slice(core::slice::from_raw_parts(filename, n));
    file[n] = 0;
}

unsafe fn CreateResetVm(anm: *mut AnmLoadedView, script: i32) -> AnmVmIdView {
    let mut manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return AnmVmIdView::new();
    }
    let vm = (*manager).AllocateVm();
    if vm.is_null() {
        return AnmVmIdView::new();
    }
    let flags = (*vm).flags35C | 0x40000000u32;
    (*vm).renderLayer = 15;
    (*vm).flags35C = flags;
    if !anm.is_null() {
        (*anm).InitializeVm(vm, script);
    }
    manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return AnmVmIdView::new();
    }
    (*manager).AddVmVariant0(vm)
}

unsafe fn CreateResetCaptionVm(
    anm: *mut AnmLoadedView,
    script: i32,
    offset: i32,
) -> AnmVmIdView {
    let mut manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return AnmVmIdView::new();
    }
    let vm = (*manager).AllocateVm();
    if vm.is_null() {
        return AnmVmIdView::new();
    }
    let flags = (*vm).flags35C | 0x40000000u32;
    let scriptWithOffset = script.wrapping_add(offset);
    (*vm).renderLayer = 15;
    (*vm).flags35C = flags;
    if !anm.is_null() {
        (*anm).InitializeVm(vm, scriptWithOffset);
    }
    manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return AnmVmIdView::new();
    }
    let id = AddVmToPrimaryBack(&mut *manager, vm);
    *id
}

unsafe fn GuiAllocatePrimaryVm(gui: *mut GuiView, script: i32) -> *mut AnmVmView {
    let loaded = (*gui).frontAnm;
    let mut manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return null_mut();
    }
    let vm = (*manager).AllocateVm();
    if vm.is_null() {
        return null_mut();
    }
    (*vm).flags35C |= 0x40000000u32;
    (*vm).renderLayer = GUI_VM_RENDER_LAYER;
    if !loaded.is_null() {
        (*loaded).InitializeVm(vm, script);
    }
    manager = g_AnmRenderManagerView;
    if manager.is_null() {
        return vm;
    }
    let node = &mut (*vm).managerNode as *mut AnmVmLayerNodeView;
    (*node).owner = vm as *mut c_void;
    (*node).next = null_mut();
    (*node).previous = null_mut();
    if (*manager).primaryVmListHead.is_null() {
        (*manager).primaryVmListHead = node;
    } else {
        let tail = (*manager).primaryVmListTail;
        if !tail.is_null() {
            if !(*tail).next.is_null() {
                (*node).next = (*tail).next;
                (*(*tail).next).previous = node;
            }
            (*tail).next = node;
            (*node).previous = tail;
        } else {
            (*manager).primaryVmListHead = node;
        }
    }
    (*manager).primaryVmListTail = node;
    (*manager).nextVmId.post_increment();
    if (*manager).nextVmId == AnmVmIdView::new() {
        (*manager).nextVmId.post_increment();
    }
    (*vm).id = (*manager).nextVmId.value;
    vm
}

unsafe fn GuiSetVmInterruptById(id: i32, interrupt: i16) {
    if id == 0 {
        return;
    }
    AnmVmIdView::from_value(id).SetInterrupt(interrupt);
}

unsafe fn ReleaseGuiVm(id: *mut AnmVmIdView, manager: *mut AnmRenderManagerView) {
    if id.is_null() {
        return;
    }
    if !manager.is_null() {
        (*manager).MarkVmForDeletion(*id);
    }
    (*id).value = 0;
}

// ---------------------------------------------------------------------------
// Gui.cpp: reset / cleanup / creation owners
// ---------------------------------------------------------------------------

// Complete stage-display reset owner (target 0x00413BC0).
pub unsafe fn GameResetGui(gui: *mut GuiView) {
    if !(*gui).updateCallback.is_null() {
        let callback = (*gui).updateCallback as *mut GuiResetCallbackView;
        (*callback).flags |= 2u32;
    }
    if !(*gui).drawCallback.is_null() {
        let callback = (*gui).drawCallback as *mut GuiResetCallbackView;
        (*callback).flags |= 2u32;
    }

    if (*gui).specialVmId9E58.value == 0 {
        (*gui).specialVmId9E58 = CreateResetVm((*gui).frontAnm, 0);
    }
    if (*gui).specialVmId9E5C.value == 0 {
        // The target discards this returned ID. Do not silently repair the
        // missing +0x9E5C publication or suppress repeated future allocation.
        let _ = CreateResetVm((*gui).frontAnm, 1);
    }

    if ((*gui).displayVms0[0].flags35C & 1) == 0 {
        let mut script: i32 = 20;
        let mut count: i32 = 10;
        while count != 0 {
            let idx = (script - 20) as usize;
            StartAnmLoadedScript(
                (*gui).frontAnm,
                &mut (*gui).displayVms0[idx] as *mut AnmVmView,
                script - 10,
            );
            StartAnmLoadedScript(
                (*gui).frontAnm,
                &mut (*gui).displayVms1[idx] as *mut AnmVmView,
                script,
            );
            count -= 1;
            script += 1;
        }
        let mut i: usize = 0;
        while i < 9 {
            StartAnmLoadedScript(
                (*gui).frontAnm,
                &mut (*gui).displayVms2[i] as *mut AnmVmView,
                i as i32 + 30,
            );
            i += 1;
        }
        i = 0;
        while i < 4 {
            StartAnmLoadedScript(
                (*gui).frontAnm,
                &mut (*gui).displayVms3[i] as *mut AnmVmView,
                i as i32 + 47,
            );
            i += 1;
        }
        i = 0;
        while i < 2 {
            StartAnmLoadedScript(
                (*gui).frontAnm,
                &mut (*gui).displayVms4[i] as *mut AnmVmView,
                i as i32 + 80,
            );
            i += 1;
        }
        i = 0;
        while i < 7 {
            StartAnmLoadedScript(
                (*gui).frontAnm,
                &mut (*gui).displayVms5[i] as *mut AnmVmView,
                i as i32 + 51,
            );
            i += 1;
        }
    }

    // The target does not clamp the life count to the nine-element array.
    ResetLifeIcons(gui, crate::GameScoreState::g_GameScoreState.history.selection.unknown030);
    let power = crate::GameScoreState::g_GameScoreState.power as i32;
    let fraction = (power % 20) * 100 / 20;
    let front = (*gui).frontAnm;
    if !front.is_null() {
        (*front).SetSprite(
            &mut (*gui).displayVms3[0] as *mut AnmVmView,
            power / 20 + 8,
        );
        (*front).SetSprite(
            &mut (*gui).displayVms3[2] as *mut AnmVmView,
            fraction / 10 + 8,
        );
        (*front).SetSprite(
            &mut (*gui).displayVms3[3] as *mut AnmVmView,
            fraction % 10 + 8,
        );
    }

    if crate::Main::g_MainSupervisorView.nextGameMode != 8 && (g_GameRuntimeFlags & 0x20) == 0 {
        let _ = CreateResetCaptionVm((*gui).stageUiAnm, 0, 0);
        let _ = CreateResetCaptionVm((*gui).stageUiAnm, 1, 0);
    }
    if (g_GameRuntimeFlags & 0x20) != 0 {
        let _ = CreateResetCaptionVm((*gui).frontAnm, 0x71, 0);
    }

    let ascii = g_AsciiManagerView;
    if !ascii.is_null() {
        StartAnmLoadedScript(
            (*ascii).asciiAnm,
            &mut (*gui).bossPositionVm as *mut AnmVmView,
            0,
        );
    }
    let resetSession = crate::GameManager::g_GameManager as *mut GuiResetSessionView;
    if crate::GameScoreState::g_GameScoreState.selectedStage == 1
        && !resetSession.is_null()
        && (*resetSession).value5C == 0
        && crate::GameScoreState::g_GameScoreState.startupValue90 == 0
    {
        let _ = CreateResetCaptionVm((*gui).frontAnm, 0x4f, 0);
    }

    if crate::Main::g_MainSupervisorView.newGameSession != 0 {
        (*gui).specialVmId9E50 =
            CreateResetCaptionVm((*gui).frontAnm, g_GameStartingStage, 0x66);
        // Reset interrupt region 1: target-local two-list/root-child walk.
        (*gui).specialVmId9E50.SetInterrupt(3);
    }
    (*gui).specialVmId9E54 =
        CreateResetCaptionVm((*gui).frontAnm, g_GameStartingStage, 0x6b);
    // Both target interrupt walks select +0x9E50, including this final walk.
    (*gui).specialVmId9E50.SetInterrupt(3);
    (*gui).bossGaugeSegmentCount = 0;
}

// Complete GUI resource/message cleanup owner (target 0x00414370).
pub unsafe fn GuiCleanupResources(gui: *mut GuiView) {
    if (g_GameRuntimeFlags & 9u32) == 0 {
        let manager = g_AnmRenderManagerView;
        if !manager.is_null() {
            let slot = &mut (*manager).loadedAnms[28] as *mut *mut AnmLoadedView;
            if !(*slot).is_null() {
                (*(*slot)).Release();
                drop(Box::from_raw(*slot));
                *slot = null_mut();
            }
        }
    } else {
        let manager = g_AnmRenderManagerView;
        if !manager.is_null() {
            (*manager).MarkLoadedVmsForDeletion((*gui).stageUiAnm);
        }
    }

    let message = (*gui).message;
    (*gui).stageUiAnm = null_mut();
    if !message.is_null() {
        GuiMessageVmView::delete_message(message);
        (*gui).message = null_mut();
    }
    if (g_GameRuntimeFlags & 9u32) == 0 {
        if !(*gui).messageFile.is_null() {
            GuiFreeMessageFile((*gui).messageFile);
            (*gui).messageFile = null_mut();
        }
        (*gui).messageFile = null_mut();
        g_GuiRetainedMessageFile491BE8 = null_mut();
    } else {
        g_GuiRetainedMessageFile491BE8 = (*gui).messageFile;
    }

    let update = (*gui).updateCallback as *mut ChainElem;
    if !update.is_null() {
        (*update).flags &= !2u32;
    }
    let manager = g_AnmRenderManagerView;
    ReleaseGuiVm(&mut (*gui).specialVmId9E14 as *mut AnmVmIdView, manager);
    let manager = g_AnmRenderManagerView;
    ReleaseGuiVm(&mut (*gui).specialVmId9E18 as *mut AnmVmIdView, manager);
    ReleaseGuiVm(&mut (*gui).bossGaugeVmId as *mut AnmVmIdView, manager);
    for i in 0..10usize {
        (*gui).bossGaugeSegmentVmIds[i].value = 0;
    }
    for i in 0..8usize {
        let slot = &mut (*gui).valueVmIds[i] as *mut AnmVmIdView;
        let vm = if manager.is_null() {
            null_mut()
        } else {
            (*manager).FindVm(*slot)
        };
        if !vm.is_null() {
            (*vm).flags35C |= GUI_ANM_DELETE_FLAG;
            if (*vm).layerNode.previous.is_null() {
                let mut child = (*vm).layerNode.next;
                while !child.is_null() {
                    let childVm = (*child).owner as *mut AnmVmView;
                    if !childVm.is_null() {
                        (*childVm).flags35C |= GUI_ANM_DELETE_FLAG;
                    }
                    child = (*child).next;
                }
            }
        }
        (*slot).value = 0;
    }
    (*gui).bossGaugeSegmentCount = 0;
}

// Target414570..4145E8 prepares the retained GUI for another stage.
pub unsafe fn GamePrepareGuiReuse414570(gui: *mut GuiView) {
    if gui.is_null() {
        return;
    }
    let message = (*gui).message;
    if !message.is_null() {
        GuiMessageVmView::delete_message(message);
        (*gui).message = null_mut();
    }
    if (g_GuiGameFlags & 9u32) == 0 {
        let manager = g_AnmRenderManagerView;
        if !manager.is_null() {
            let slot = &mut (*manager).loadedAnms[28] as *mut *mut AnmLoadedView;
            if !(*slot).is_null() {
                (*(*slot)).Release();
                drop(Box::from_raw(*slot));
                *slot = null_mut();
            }
        }
        (*gui).stageUiAnm = null_mut();
        if !(*gui).messageFile.is_null() {
            GuiFreeMessageFile((*gui).messageFile);
            (*gui).messageFile = null_mut();
        }
        (*gui).messageFile = null_mut();
    }
}

// Registered update-chain callback at target 0x00415AE0.
pub unsafe extern "C" fn GuiUpdateCallback(owner: *mut c_void) -> i32 {
    GuiView::UpdateStageElements(owner as *mut GuiView)
}

// Gui.cpp: ScriptViewerCreateGui.
pub unsafe fn ScriptViewerCreateGui() -> *mut c_void {
    let mut gui = Box::new(GuiView::zeroed());
    let ptr = &mut *gui as *mut GuiView;
    GuiView::construct_at(ptr);
    if (*ptr).Initialize() != 0 {
        GuiView::destructor(ptr);
        drop(gui);
        return null_mut();
    }
    Box::into_raw(gui) as *mut c_void
}

// ---------------------------------------------------------------------------
// Unported FrontEnd.cpp / ResultMenu.cpp dependencies (explicit stubs)
// ---------------------------------------------------------------------------

// FrontEnd.cpp functions used by Gui.cpp (real bodies in FrontEnd.rs).
pub use crate::FrontEnd::{GameQueueScaledSoundCommand, ResultMenuFindScript};

pub unsafe fn GameCompleteStageTransition(menu: *mut c_void) {
    crate::FrontEnd::GameCompleteStageTransition(
        menu as *mut crate::ResultMenu::ResultMenuView,
    );
}

pub static mut g_GuiView: *mut GuiView = null_mut();

// ---------------------------------------------------------------------------
// Gui.cpp extern globals
// ---------------------------------------------------------------------------


pub static mut g_GuiHighScore: i32 = 0;
pub static mut g_GuiCharacter: i32 = 0;
pub static mut g_GuiShotType: i32 = 0;
// ProductData.asm aliases g_GuiDifficulty / g_GameStartingStage / g_ReplayDifficulty
// (and g_EnemyDifficulty) at 0x474C74; share the ReplayManager owner here.
pub use crate::ReplayManager::g_ReplayDifficulty as g_GuiDifficulty;
pub use crate::ReplayManager::g_ReplayDifficulty as g_GameStartingStage;
// ProductData.asm aliases crate::GameScoreState::g_GameScoreState.selectedStage / crate::GameScoreState::g_GameScoreState.selectedStage / crate::GameScoreState::g_GameScoreState.selectedStage
// at 0x474C7C with g_GameStartupMode; share the ReplayHeaderStamp owner.
pub use self::g_GameRuntimeFlags as g_GuiGameFlags;
// ProductData.asm aliases g_GuiInputCurrent / g_PlayerInputBits (0x4917DC).
pub use crate::Player::g_PlayerInputBits as g_GuiInputCurrent;
pub static mut g_GuiInputEdges: u32 = 0;
pub static mut g_GuiSupervisorFlags: u32 = 0;
// ProductData.asm 0x46D... (native little-endian dwords).
pub static mut g_GuiNormalExtendScores: [i32; 5] =
    [2_000_000, 4_000_000, 8_000_000, 15_000_000, 1_000_000_000];
pub static mut g_GuiExtraExtendScores: [i32; 3] = [3_000_000, 10_000_000, 1_000_000_000];
pub static mut g_GuiPersistentData: *mut u8 = null_mut();
pub static mut g_GuiRetainedMessageFile491BE8: *mut c_void = null_mut();
pub static mut g_ScriptViewerStageRoute: *mut c_void = null_mut();
pub use crate::EnemyGameState::g_EnemyGameState as g_GuiGameOwner;

// GameManager-side globals referenced by the ported GUI code.
// Canonical owner is ReplayHeaderStamp.rs (re-exported for GUI code).
pub static mut g_GameRuntimeFlags: u32 = 0;

// ---------------------------------------------------------------------------
// Minimal local views of not-yet-ported external types (consolidated modules
// re-exported under the original GUI-facing names).
// ---------------------------------------------------------------------------

// Canonical Player / PlayerFloat3 / g_Player live in BulletManager.rs; the
// full Player layout is crate::Player::Player (layout-compatible prefix).
pub use crate::BulletManager::{g_Player, Player, PlayerFloat3};

// Canonical enemy views live in Enemy.rs (consolidated); re-exported under the
// same names for the GUI modules.
pub use crate::Enemy::{
    EnemyFullObjectView, EnemyListNodeView, EnemyManagerView, EnemyMotionView, EnemyRuntimeView,
};

pub static mut g_EnemyManager: *mut EnemyManagerView = null_mut();
pub static mut g_EnemyLaserManager: *mut c_void = null_mut();

// Canonical bullet manager globals/types live in BulletManager.rs.
pub use crate::BulletManager::{g_EnemyBulletManager, BulletManagerView, BulletRuntimeView};

// Full EnemyEffectWaitNode / EnemyEffectWaitManager from EnemyLaser.hpp.
// `cancelPosition` sits at native +0x440 (see
// ENEMY_EFFECT_WAIT_CANCEL_POSITION_OFFSET in EnemyLaser.rs).
#[repr(C)]
pub struct EnemyEffectWaitNode {
    pub __vtable: *const c_void,
    pub unknown004: u32,
    pub next: *mut EnemyEffectWaitNode,
    pub state: i32,
    pub unknown010: [u8; 0x40],
    pub flag50: u8,
}

impl EnemyEffectWaitNode {
    // EnemyLaser.cpp: EnemyEffectWaitNode::ApplyClear (virtual; not ported).
    pub fn ApplyClear(&mut self, mode: i32) -> u32 {
        unsafe {
            let laser = self as *mut Self as *mut crate::EnemyLaser::EnemyLaserConstructionBaseView;
            (*laser).Clear(mode) as u32
        }
    }
}

#[repr(C)]
pub struct EnemyEffectWaitManager {
    pub unknown000: [u8; 0x18],
    pub head: *mut EnemyEffectWaitNode,
    pub unknown01C: [u8; 0x440 - 0x1c],
    pub cancelPosition: PlayerFloat3,
}

// Canonical ReplayManager types/constants/global live in ReplayManager.rs.
pub use crate::ReplayManager::{
    g_ReplayManager, ReplayManager, ReplayManagerMode, REPLAY_MANAGER_LOAD_ONLY,
    REPLAY_MANAGER_PLAYBACK, REPLAY_MANAGER_RECORD,
};

// Partial GameStatistics views (GameStatistics.hpp). The spell-history
// records are read by EnemyEndSpell.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameStatisticsSpellHistoryEntryView {
    pub name: [u8; 0x80],
    pub captures: i32,
    pub attempts: i32,
    pub spellIndex: i32,
    pub difficulty: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameStatisticsRankScoreSlot {
    pub score: i32,
    pub active: u8,
    pub status: u8,
    pub playerName: [u8; 9],
    pub reserved0F: u8,
    pub extra: u32,
    pub padding: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameStatisticsRecord {
    pub magic: u16,
    pub unknown02: u16,
    pub checksum: u32,
    pub unknown08: u32,
    pub recordIndex: u32,
    pub rankScores: [[GameStatisticsRankScoreSlot; 10]; 5],
    pub sessionStarts: i32,
    pub activeFrames: i32,
    pub unknown4C8: [u8; 0x59c - 0x4c8],
    pub spellHistory: [GameStatisticsSpellHistoryEntryView; 110],
    pub paddingAfterSpellHistory: [u8; 0x437c - (0x59c + 0x90 * 110)],
}

impl GameStatisticsRecord {
    pub fn SpellHistoryAt(
        &mut self,
        spellIndex: i32,
    ) -> *mut GameStatisticsSpellHistoryEntryView {
        unsafe { self.spellHistory.as_mut_ptr().add(spellIndex as usize) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GameStatisticsTail {
    pub magic: u16,
    pub unknown002: u16,
    pub checksum: u32,
    pub payload: [u8; 0x440],
}

#[repr(C)]
pub struct GameStatisticsOwner {
    pub header: *mut c_void,
    pub loadedPayload: *mut u8,
    pub records: [GameStatisticsRecord; 7],
    pub tail: GameStatisticsTail,
}

pub static mut g_GameStatisticsRows: *mut GameStatisticsOwner = null_mut();

// Opaque GameManager chain owner aliases (forward-declared in Gui.cpp /
// GuiSpellNotice.cpp).
pub struct GameChainOwnerView;
// Real owner: StageLifecycle::g_StagePrimary (same alias exported by
// GameManager.rs as g_GameAnimationSlots). Consolidated here; no duplicate
// placeholder static.
pub use crate::StageLifecycle::g_StagePrimary as g_GameAnimationSlots;
pub static mut g_GameOwner477830: *mut GameChainOwnerView = null_mut();

// Unused helper to keep ChainElem visible for consumers of Gui globals that
// store callback tasks as void* (cast in Gui.cpp).
pub type GuiCallbackTask = *mut ChainElem;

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
    fn message_instruction_helpers() {
        let mut record = [0u8; 16];
        record[0] = 0x34;
        record[1] = 0x12; // time = 0x1234
        record[2] = 14; // opcode
        record[3] = 4; // payload size
        record[4..8].copy_from_slice(&(-123456i32).to_le_bytes());

        let p = record.as_mut_ptr();
        assert_eq!(GuiMessageInstructionTime(p), 0x1234);
        assert_eq!(GuiMessageInstructionOpcode(p), 14);
        assert_eq!(GuiMessageInstructionIntArgument(p), -123456);

        let payload = GuiMessageInstructionPayload(p);
        assert_eq!(payload as usize, p as usize + 4);
        let next = GuiMessageInstructionNext(p);
        assert_eq!(next as usize, p as usize + 8);

        record[3] = 0xff;
        let nextWrap = GuiMessageInstructionNext(p);
        assert_eq!(nextWrap as usize, p as usize + 4 + 0xff);
    }

    #[test]
    fn message_vm_id_storage_overlay() {
        let mut storage = GuiMessageVmIdStorageView::new();
        assert_eq!(storage.value, 0);
        assert_eq!(core::mem::size_of::<GuiMessageVmIdStorageView>(), 4);

        storage.set_id(AnmVmIdView::from_value(0x1234));
        assert_eq!(storage.value, 0x1234);
        assert_eq!(storage.as_id().value, 0x1234);
        {
            let id = storage.as_id_mut();
            id.value = 77;
        }
        assert_eq!(storage.value, 77);

        // SetInterrupt is a no-op with a null render manager, but must not panic.
        let _guard = lock();
        unsafe {
            let previous = g_AnmRenderManagerView;
            g_AnmRenderManagerView = null_mut();
            storage.SetInterrupt(7);
            g_AnmRenderManagerView = previous;
        }
        assert_eq!(storage.value, 77);
    }

    #[test]
    fn boss_gauge_value_layout() {
        assert_eq!(core::mem::size_of::<GuiBossGaugeValueView>(), 8);
        assert_eq!(
            core::mem::offset_of!(GuiBossGaugeValueView, color),
            4
        );
        let value = GuiBossGaugeValueView {
            value: 0.5,
            color: 0xff00_ff00,
        };
        assert_eq!(value.color, 0xff00_ff00);
    }

    #[test]
    fn lives_display_count_sets_and_clears_flag_two() {
        let mut gui = GuiView::zeroed();
        let ptr = &mut gui as *mut GuiView;
        unsafe {
            GuiSetLivesDisplayCount(ptr, 3);
        }
        for i in 0..9 {
            let flags = gui.displayVms2[i].flags35C & 2;
            if i < 3 {
                assert_eq!(flags, 2, "slot {i} should be visible");
            } else {
                assert_eq!(flags, 0, "slot {i} should be hidden");
            }
        }
        unsafe {
            GuiSetLivesDisplayCountMember(ptr, 0);
        }
        for i in 0..9 {
            assert_eq!(gui.displayVms2[i].flags35C & 2, 0);
        }
        // Other flags are preserved by the clear path.
        gui.displayVms2[4].flags35C = 0xffff_ffff;
        gui.SetLivesDisplayCount(0);
        assert_eq!(gui.displayVms2[4].flags35C, 0xffff_fffd);
    }

    #[test]
    fn opcode_enum_and_flag_bits() {
        assert_eq!(GuiMessageOpcodeView::GUI_MSG_END as i32, 0);
        assert_eq!(GuiMessageOpcodeView::GUI_MSG_ENEMY_PORTRAIT_EXIT as i32, 23);
        assert_eq!(GUI_MSG_WAIT, 10);
        assert_eq!(GUI_MSG_TEXT_LINE_ALTERNATING, 16);
        assert_eq!(GUI_VM_RENDER_LAYER, 15);
        assert_eq!(GUI_INPUT_ADVANCE, 0x100);
        assert_eq!(GUI_INPUT_CANCEL_MASK, 0x1001);
        assert_eq!(GUI_ANM_DELETE_FLAG, 0x0400_0000);

        let mut bits = GuiMessageFlagBitsView { value: 0xffff_fffe };
        assert_eq!(bits.skippable(), 0);
        bits.set_skippable(3);
        assert_eq!(bits.value, 0xffff_ffff);
        bits.set_skippable(2);
        assert_eq!(bits.value, 0xffff_fffe);
    }

    #[test]
    fn message_sprite_operand_and_side_positions() {
        let mut record = [0u8; 8];
        record[0..2].copy_from_slice(&7u16.to_le_bytes());
        record[2] = 12;
        record[3] = 4;
        record[4..8].copy_from_slice(&(-5i32).to_le_bytes());
        unsafe {
            assert_eq!(GuiMessageSpriteCommandOperand(record.as_ptr()), -5);
            let cmd = record.as_ptr() as *const GuiMessageSpriteCommandView;
            assert_eq!(
                core::mem::offset_of!(GuiMessageSpriteCommandView, operand),
                4
            );
            let _ = cmd;
        }
        assert_eq!(core::mem::size_of::<GuiMessageSpriteCommandView>(), 8);

        let mut message = GuiMessageVmView::zeroed();
        message.textPositions[0] = AnmFloat3View::from_xyz(8.0, 0.0, 0.0);
        message.textPositions[1] = AnmFloat3View::from_xyz(24.0, 0.0, 0.0);
        unsafe {
            message.activeSide = 0;
            let p0 = GuiMessageSideTextPosition(&message);
            assert_eq!(*p0, message.textPositions[0]);
            message.activeSide = 1;
            let p1 = GuiMessageSideTextPosition(&message);
            assert_eq!(*p1, message.textPositions[1]);
        }
    }

    #[test]
    fn stage_clear_count_uses_persistent_profile_offset() {
        let _guard = lock();
        unsafe {
            let previous = g_GuiPersistentData;
            let mut state = [0i32; 16];
            state[10] = 1; // character
            state[11] = 2; // shot
            state[13] = 3; // difficulty
            state[15] = 4; // stage
            let offset = 5u32 * 0x437cu32 + 3u32 * 4 + 0x4d0;
            let mut profile = vec![0u8; offset as usize + 8];
            g_GuiPersistentData = profile.as_mut_ptr();
            let ptr = GuiStageClearCount(state.as_ptr());
            assert_eq!(
                ptr as usize,
                profile.as_mut_ptr() as usize + offset as usize
            );
            *ptr = 7;
            assert_eq!(
                *((profile.as_ptr() as usize + offset as usize) as *const i32),
                7
            );
            g_GuiPersistentData = previous;
        }
    }

    #[test]
    fn message_destructor_clears_ids_with_null_manager() {
        let _guard = lock();
        unsafe {
            let previous = g_AnmRenderManagerView;
            g_AnmRenderManagerView = null_mut();
            let mut message = GuiMessageVmView::zeroed();
            for slot in 0..GUI_MESSAGE_VM_COUNT {
                message.vmIds[slot].value = 100 + slot as i32;
            }
            GuiMessageVmView::destructor(&mut message as *mut GuiMessageVmView);
            for slot in 0..GUI_MESSAGE_VM_COUNT {
                assert_eq!(message.vmIds[slot].value, 0);
            }
            g_AnmRenderManagerView = previous;
        }
    }

    #[test]
    fn run_handles_skippable_and_end_opcodes() {
        let _guard = lock();
        unsafe {
            let previousCurrent = g_GuiInputCurrent;
            let previousEdges = g_GuiInputEdges;
            let previousState = crate::GameScoreState::g_GameScoreState.dialogIndex;
            let previousAux = crate::GameScoreState::g_GameScoreState.dialogState;
            g_GuiInputCurrent = 0;
            g_GuiInputEdges = 0;
            crate::GameScoreState::g_GameScoreState.dialogIndex = 1;
            crate::GameScoreState::g_GameScoreState.dialogState = 5;

            let mut record = [0u8; 12];
            // Instruction 0: SET_SKIPPABLE time=0 payload={1}
            record[0] = 0;
            record[1] = 0;
            record[2] = GUI_MSG_SET_SKIPPABLE as u8;
            record[3] = 1;
            record[4] = 1;
            // Instruction 1 (offset 5): END time=0 payload size 0
            record[5] = 0;
            record[6] = 0;
            record[7] = GUI_MSG_END as u8;
            record[8] = 0;

            let mut message = GuiMessageVmView::zeroed();
            message.flags = 0;
            message.currentInstruction = record.as_mut_ptr();
            message.instructionTimer.current = 0;

            let result = GuiMessageVmView::Run(&mut message as *mut GuiMessageVmView);
            assert_eq!(result, -1);
            assert_eq!(message.flags & 1, 1);
            assert_eq!(crate::GameScoreState::g_GameScoreState.dialogIndex, 0);
            assert_eq!(crate::GameScoreState::g_GameScoreState.dialogState, 0);

            g_GuiInputCurrent = previousCurrent;
            g_GuiInputEdges = previousEdges;
            crate::GameScoreState::g_GameScoreState.dialogIndex = previousState;
            crate::GameScoreState::g_GameScoreState.dialogState = previousAux;
        }
    }

    #[test]
    fn run_wait_returns_zero_while_timer_active() {
        let _guard = lock();
        unsafe {
            let previousCurrent = g_GuiInputCurrent;
            let previousEdges = g_GuiInputEdges;
            g_GuiInputCurrent = 0;
            g_GuiInputEdges = 0;

            let mut record = [0u8; 8];
            record[0] = 0;
            record[1] = 0;
            record[2] = GUI_MSG_WAIT as u8;
            record[3] = 4;
            record[4..8].copy_from_slice(&5i32.to_le_bytes());

            let mut message = GuiMessageVmView::zeroed();
            message.flags = 0;
            message.currentInstruction = record.as_mut_ptr();
            message.instructionTimer.current = 0;
            message.waitTimer.SetCurrent(0);

            let result = GuiMessageVmView::Run(&mut message as *mut GuiMessageVmView);
            assert_eq!(result, 0);
            assert_eq!(message.waitTimer.current, 4);

            g_GuiInputCurrent = previousCurrent;
            g_GuiInputEdges = previousEdges;
        }
    }

    #[test]
    fn reset_life_icons_matches_lives_display_count() {
        for count in 0..=8 {
            let mut a = GuiView::zeroed();
            let mut b = GuiView::zeroed();
            unsafe {
                ResetLifeIcons(&mut a as *mut GuiView, count);
                GuiSetLivesDisplayCount(&mut b as *mut GuiView, count);
            }
            for i in 0..9 {
                assert_eq!(a.displayVms2[i].flags35C & 2, b.displayVms2[i].flags35C & 2);
            }
        }
    }

    #[test]
    fn construct_at_sets_owner_flag_and_global() {
        let _guard = lock();
        unsafe {
            let previous = g_GuiView;
            let mut gui = GuiView::zeroed();
            let ptr = &mut gui as *mut GuiView;
            GuiView::construct_at(ptr);
            assert_eq!(gui.ownerFlags & 2, 2);
            assert_eq!(g_GuiView as usize, ptr as usize);
            g_GuiView = previous;
        }
    }

    #[test]
    fn load_data_fails_cleanly_without_manager() {
        let _guard = lock();
        unsafe {
            let previousManager = g_AnmRenderManagerView;
            g_AnmRenderManagerView = null_mut();
            let error = core::ptr::addr_of_mut!(
                crate::GameErrorContext::g_GameErrorContext
            );
            let prevBuffer = (*error).m_Buffer.clone();
            let prevEnd = (*error).m_BufferEnd;
            let prevFatal = (*error).m_Fatal;

            let mut gui = GuiView::zeroed();
            let result = gui.LoadData();
            assert_eq!(result, -1);
            assert!((*error).m_Buffer.len() > 0);

            (*error).m_Buffer = prevBuffer;
            (*error).m_BufferEnd = prevEnd;
            (*error).m_Fatal = prevFatal;
            g_AnmRenderManagerView = previousManager;
        }
    }

    #[test]
    fn game_reset_gui_null_safe_path_sets_life_icons() {
        let _guard = lock();
        unsafe {
            let previousManager = g_AnmRenderManagerView;
            let previousAscii = g_AsciiManagerView;
            let previousLives = crate::GameScoreState::g_GameScoreState.history.selection.unknown030;
            let previousPower = crate::GameScoreState::g_GameScoreState.power;
            let previousTransition = crate::Main::g_MainSupervisorView.nextGameMode;
            let previousRuntimeFlags = g_GameRuntimeFlags;
            let previousStartupMode = crate::GameScoreState::g_GameScoreState.selectedStage;
            let previousNewSession = crate::Main::g_MainSupervisorView.newGameSession;
            let previousStartingStage = g_GameStartingStage;
            let previousGameManager = crate::GameManager::g_GameManager;

            g_AnmRenderManagerView = null_mut();
            g_AsciiManagerView = null_mut();
            crate::GameScoreState::g_GameScoreState.history.selection.unknown030 = 3;
            crate::GameScoreState::g_GameScoreState.power = 45;
            crate::Main::g_MainSupervisorView.nextGameMode = 0;
            g_GameRuntimeFlags = 0;
            crate::GameScoreState::g_GameScoreState.selectedStage = 0;
            crate::Main::g_MainSupervisorView.newGameSession = 0;
            g_GameStartingStage = 0;
            crate::GameManager::g_GameManager = null_mut();

            let mut gui = GuiView::zeroed();
            GameResetGui(&mut gui as *mut GuiView);
            for i in 0..9 {
                let visible = gui.displayVms2[i].flags35C & 2;
                if i < 3 {
                    assert_eq!(visible, 2);
                } else {
                    assert_eq!(visible, 0);
                }
            }
            assert_eq!(gui.bossGaugeSegmentCount, 0);

            g_AnmRenderManagerView = previousManager;
            g_AsciiManagerView = previousAscii;
            crate::GameScoreState::g_GameScoreState.history.selection.unknown030 = previousLives;
            crate::GameScoreState::g_GameScoreState.power = previousPower;
            crate::Main::g_MainSupervisorView.nextGameMode = previousTransition;
            g_GameRuntimeFlags = previousRuntimeFlags;
            crate::GameScoreState::g_GameScoreState.selectedStage = previousStartupMode;
            crate::Main::g_MainSupervisorView.newGameSession = previousNewSession;
            g_GameStartingStage = previousStartingStage;
            crate::GameManager::g_GameManager = previousGameManager;
        }
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn gui_layout_matches_native_32bit() {
        assert_eq!(core::mem::size_of::<GuiMessageVmView>(), 0x90);
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, lifetimeTimer),
            0x04
        );
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, instructionTimer),
            0x18
        );
        assert_eq!(core::mem::offset_of!(GuiMessageVmView, waitTimer), 0x2c);
        assert_eq!(core::mem::offset_of!(GuiMessageVmView, vmIds), 0x40);
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, currentInstruction),
            0x5c
        );
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, textPositions),
            0x60
        );
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, inputCooldown),
            0x78
        );
        assert_eq!(core::mem::offset_of!(GuiMessageVmView, flags), 0x7c);
        assert_eq!(
            core::mem::offset_of!(GuiMessageVmView, textColors),
            0x88
        );

        assert_eq!(core::mem::size_of::<GuiView>(), 0x9ed0);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms0), 0x0010);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms1), 0x24c8);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms2), 0x4980);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms3), 0x6a8c);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms4), 0x793c);
        assert_eq!(core::mem::offset_of!(GuiView, displayVms5), 0x8094);
        assert_eq!(core::mem::offset_of!(GuiView, bossPositionVm), 0x9a48);
        assert_eq!(core::mem::offset_of!(GuiView, valueVmIds), 0x9df4);
        assert_eq!(core::mem::offset_of!(GuiView, bossGaugeVmId), 0x9e24);
        assert_eq!(
            core::mem::offset_of!(GuiView, bossGaugeSegmentVmIds),
            0x9e28
        );
        assert_eq!(core::mem::offset_of!(GuiView, frameTimer), 0x9e60);
        assert_eq!(core::mem::offset_of!(GuiView, stageUiAnm), 0x9e80);
        assert_eq!(
            core::mem::offset_of!(GuiView, bossGaugeDisplayed),
            0x9e84
        );
        assert_eq!(core::mem::offset_of!(GuiView, bossGaugeValues), 0x9e94);
        assert_eq!(core::mem::offset_of!(GuiView, guiFlags), 0x9eb4);
        assert_eq!(core::mem::offset_of!(GuiView, message), 0x9eb8);
        assert_eq!(core::mem::offset_of!(GuiView, frontAnm), 0x9ec8);
        assert_eq!(core::mem::offset_of!(GuiView, endingCounter), 0x9ecc);
        assert_eq!(
            core::mem::offset_of!(GuiView, specialVmId9E50),
            0x9e50
        );
        assert_eq!(
            core::mem::offset_of!(GuiView, bossGaugeSegmentCount),
            0x9e90
        );
    }
}
