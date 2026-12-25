// Port of ReplayStageRestore.cpp
//   ReplayStageDataHeader::ReplayStageDataHeader()
//   GameRestoreReplayState
//   ReplayRestoreStagePosition
//
// SetFaith / SetTimerCurrent bodies live in ItemManager.cpp in the original
// tree; ItemManager.rs is not ported yet, so local helpers are provided here
// (prefixed to avoid clashing with the future GameScoreStateView methods).

use core::ptr::{addr_of_mut, write_unaligned};

use crate::GameScoreState::{g_GameScoreState, GameScoreStateView};
use crate::Main::g_MainSupervisorView;
use crate::Player::Player;
use crate::ReplayManager::{
    g_ReplayStageValue1B8, ReplayManager, ReplayStageDataHeader, REPLAY_MANAGER_PLAYBACK,
    REPLAY_MANAGER_RECORD,
};
use crate::Rng::g_RngView;

// Target 42A6A0 constructs a zeroed 0x1C4-byte stage header before publishing
// its pointer; the allocation-null branch precedes the unchecked header use.
impl ReplayStageDataHeader {
    pub fn new() -> Self {
        Self::zeroed()
    }
}

// GameScoreStateView::SetFaith (body in ItemManager.cpp).
pub(crate) unsafe fn ReplaySetFaith(state: *mut GameScoreStateView, amount: i32) {
    (*state).faith = amount / 10;
    let timer = addr_of_mut!((*state).timer);
    if ((*timer).flags & 1u32) == 0 {
        (*timer).current = 0;
        (*timer).previous = -999999;
        (*timer).subframe = 0.0;
        (*timer).scale = addr_of_mut!(crate::GameScoreState::g_PlayerTimerScale);
        (*timer).flags |= 1u32;
    }
    (*timer).current = 0;
    (*timer).subframe = 0.0;
    (*timer).previous = -1;
}

// GameScoreStateView::SetTimerCurrent (body in ItemManager.cpp).
pub(crate) unsafe fn ReplaySetTimerCurrent(state: *mut GameScoreStateView, value: i32) {
    let timer = addr_of_mut!((*state).timer);
    if ((*timer).flags & 1u32) == 0 {
        (*timer).current = 0;
        (*timer).previous = -999999;
        (*timer).subframe = 0.0;
        (*timer).scale = addr_of_mut!(crate::GameScoreState::g_PlayerTimerScale);
        (*timer).flags |= 1u32;
    }
    (*timer).current = value;
    // Native timer publication stores the low 32 bits even at INT_MIN.
    let previousBits = (value as u32).wrapping_sub(1u32);
    (*timer).previous = previousBits as i32;
    (*timer).subframe = value as f32;
}

// Complete stage restoration used by GameManagerInitialize at 417AFB.
// The meaningful manager parameter naturally derives the private EBX / RET.
pub unsafe fn GameRestoreReplayState(replay: *mut ReplayManager) {
    if replay.is_null() {
        return;
    }
    let selectedStage = crate::ReplayHeaderStamp::g_GameStartupMode;
    if (*replay).mode == REPLAY_MANAGER_RECORD {
        let header = Box::into_raw(Box::new(ReplayStageDataHeader::new()));
        (*replay).stageHeaders[selectedStage as usize] = header;
        (*header).unknown002 = g_RngView.seed;
        g_RngView.generationCount = 0;
        (*header).stageIndex = selectedStage as i16;
        (*header).set_unknownFlag1C0(g_MainSupervisorView.newGameSession as u32);
    } else if (*replay).mode == REPLAY_MANAGER_PLAYBACK {
        let state = addr_of_mut!((*replay).stageStates[selectedStage as usize]);
        (*state).recordCursor = (*state).recordStart;
        (*state).fpsCursor = (*state).fpsStart;
        (*state).recordIndex = 0;
        let header = (*state).header;
        if header.is_null() {
            return;
        }
        g_RngView.seed = (*header).unknown002;
        g_RngView.generationCount = 0;
        let score = addr_of_mut!(g_GameScoreState);
        (*score).score = (*header).unknown00C as i32;
        (*score).power = (*header).unknown010 as i16;
        ReplaySetFaith(
            score,
            (*header).unknown014.wrapping_mul(10) as i32,
        );
        ReplaySetTimerCurrent(score, (*header).unknown018 as i32);
        // *reinterpret_cast<int *>(g_GameScoreState.unknown28 + 8) = unknown01C;
        // unknown28 + 8 is the first 4-byte word of history.selection.
        (*score).history.selection.unknown030 = (*header).unknown01C as i32;
        (*score).rank = (*header).unknown020 as i32;
        // *reinterpret_cast<int *>(g_GameScoreState.unknown44 + 12) = unknown1B4;
        let unknown44 = addr_of_mut!((*score).unknown44) as *mut u8;
        write_unaligned(unknown44.add(12) as *mut i32, (*header).unknown1B4 as i32);
        g_ReplayStageValue1B8 =
            (*(*replay).stageStates[selectedStage as usize].header).unknown1B8;
    }
}

// Target 428E10 copies signed fixed-point coordinates, publishes their float
// counterparts and marks all four option positions for reset.
pub unsafe fn ReplayRestoreStagePosition(runtime: *mut Player, position: *const u32) {
    (*runtime).positionX = *position as i32;
    (*runtime).positionY = *position.add(1) as i32;
    // Publish both fixed-point coordinates before converting them for display.
    (*runtime).drawPosition.x = (*runtime).positionX as f32 * 0.01f32;
    (*runtime).drawPosition.y = (*runtime).positionY as f32 * 0.01f32;
    for i in 0..4usize {
        (*runtime).options[i].resetFlag = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameScoreState::{g_GameScoreState, g_GameStartupState};
    use crate::Platform::g_PlatformTestLock;
    use crate::ReplayManager::{
        ReplayManager, ReplayStageDataHeader, ReplayStageState, REPLAY_MANAGER_PLAYBACK,
        REPLAY_MANAGER_RECORD,
    };
    use crate::Rng::g_RngView;

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[test]
    fn stage_header_constructor_is_zeroed() {
        let header = ReplayStageDataHeader::new();
        assert_eq!(header.stageIndex, 0);
        assert_eq!(header.recordCount, 0);
        assert_eq!(header.payloadSize, 0);
        assert_eq!(header.unknown1C0, 0);
        assert_eq!(header.unknownFlag1C0(), 0);
    }

    #[test]
    fn restore_stage_position_copies_fixed_and_float_coords() {
        let mut player = Box::new(Player::zeroed());
        let position: [u32; 2] = [12345u32, (-6789i32) as u32];
        unsafe {
            ReplayRestoreStagePosition(&mut *player as *mut Player, position.as_ptr());
            assert_eq!(player.positionX, 12345);
            assert_eq!(player.positionY, -6789);
            assert_eq!(player.drawPosition.x, 12345.0f32 * 0.01f32);
            assert_eq!(player.drawPosition.y, -6789.0f32 * 0.01f32);
            for i in 0..4 {
                assert_eq!(player.options[i].resetFlag, 1);
            }
        }
    }

    #[test]
    fn game_restore_replay_state_record_allocates_header() {
        let _guard = lock();
        unsafe {
            let prev_selected = crate::ReplayHeaderStamp::g_GameStartupMode;
            let prev_seed = g_RngView.seed;
            let prev_gen = g_RngView.generationCount;
            let prev_new_session = g_MainSupervisorView.newGameSession;

            crate::ReplayHeaderStamp::g_GameStartupMode = 3;
            g_RngView.seed = 0x4321;
            g_RngView.generationCount = 7;
            g_MainSupervisorView.newGameSession = 1;

            let mut replay = ReplayManager::zeroed();
            replay.mode = REPLAY_MANAGER_RECORD;
            GameRestoreReplayState(&mut replay as *mut ReplayManager);
            let header = replay.stageHeaders[3];
            assert!(!header.is_null());
            assert_eq!((*header).stageIndex, 3);
            assert_eq!((*header).unknown002, 0x4321);
            assert_eq!(g_RngView.generationCount, 0);
            assert_eq!((*header).unknownFlag1C0(), 1);

            crate::ReplayHeaderStamp::g_GameStartupMode = prev_selected;
            g_RngView.seed = prev_seed;
            g_RngView.generationCount = prev_gen;
            g_MainSupervisorView.newGameSession = prev_new_session;
            // replay.stageHeaders[3] is freed by ReplayManager::drop.
        }
    }

    #[test]
    fn game_restore_replay_state_playback_restores_score_and_rng() {
        let _guard = lock();
        unsafe {
            let prev_selected = crate::ReplayHeaderStamp::g_GameStartupMode;
            let prev_score = g_GameScoreState.score;
            let prev_power = g_GameScoreState.power;
            let prev_faith = g_GameScoreState.faith;
            let prev_rank = g_GameScoreState.rank;
            let prev_timer = g_GameScoreState.timer.current;
            let prev_seed = g_RngView.seed;
            let prev_gen = g_RngView.generationCount;
            let prev_unknown030 = g_GameScoreState.history.selection.unknown030;
            let prev_unknown44 = g_GameScoreState.unknown44;
            let prev_1b8 = g_ReplayStageValue1B8;

            let mut header = ReplayStageDataHeader::new();
            header.stageIndex = 2;
            header.unknown002 = 0x1111;
            header.unknown00C = 9000;
            header.unknown010 = 55;
            header.unknown014 = 123; // *10 / 10 => 123
            header.unknown018 = 777;
            header.unknown01C = 0x0a0b_0c0d;
            header.unknown020 = 42;
            header.unknown1B4 = 678;
            header.unknown1B8 = 0x1234_5678;

            let mut replay = ReplayManager::zeroed();
            replay.mode = REPLAY_MANAGER_PLAYBACK;
            crate::ReplayHeaderStamp::g_GameStartupMode = 2;
            let state = &mut replay.stageStates[2] as *mut ReplayStageState;
            (*state).header = &mut header as *mut ReplayStageDataHeader;
            (*state).recordStart = 0x1000usize as *mut u8;
            (*state).fpsStart = 0x2000usize as *mut u8;
            (*state).recordCursor = core::ptr::null_mut();
            (*state).fpsCursor = core::ptr::null_mut();
            (*state).recordIndex = 99;

            GameRestoreReplayState(&mut replay as *mut ReplayManager);

            assert_eq!((*state).recordCursor, (*state).recordStart);
            assert_eq!((*state).fpsCursor, (*state).fpsStart);
            assert_eq!((*state).recordIndex, 0);
            assert_eq!(g_RngView.seed, 0x1111);
            assert_eq!(g_RngView.generationCount, 0);
            assert_eq!(g_GameScoreState.score, 9000);
            assert_eq!(g_GameScoreState.power, 55);
            assert_eq!(g_GameScoreState.faith, 123);
            assert_eq!(g_GameScoreState.timer.current, 777);
            assert_eq!(g_GameScoreState.history.selection.unknown030, 0x0a0b_0c0d_i32);
            assert_eq!(g_GameScoreState.rank, 42);
            let unknown44 = addr_of_mut!(g_GameScoreState.unknown44) as *mut u8;
            let stored = core::ptr::read_unaligned(unknown44.add(12) as *const i32);
            assert_eq!(stored, 678);
            assert_eq!(g_ReplayStageValue1B8, 0x1234_5678);

            // Restore globals for other tests.
            crate::ReplayHeaderStamp::g_GameStartupMode = prev_selected;
            g_GameScoreState.score = prev_score;
            g_GameScoreState.power = prev_power;
            g_GameScoreState.faith = prev_faith;
            g_GameScoreState.rank = prev_rank;
            g_GameScoreState.timer.current = prev_timer;
            g_RngView.seed = prev_seed;
            g_RngView.generationCount = prev_gen;
            g_GameScoreState.history.selection.unknown030 = prev_unknown030;
            g_GameScoreState.unknown44 = prev_unknown44;
            g_ReplayStageValue1B8 = prev_1b8;
            let _ = g_GameStartupState.rankResetCounter;
        }
    }
}
