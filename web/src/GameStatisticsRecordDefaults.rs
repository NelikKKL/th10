// Port of GameStatisticsRecordDefaults.cpp.

use core::mem::size_of;
use core::ptr;

use crate::GameStatistics::GameStatisticsRecord;
use crate::GameStatisticsRankCount::g_GameStatisticsRankKind;

// Target 0x0042ACB0..0x0042ADC1: the full 274-byte score defaults owner.
pub unsafe fn InitializeGameStatisticsRecord(record: *mut GameStatisticsRecord) {
    ptr::write_bytes(record as *mut u8, 0, size_of::<GameStatisticsRecord>());
    (*record).magic = 0x5243;
    (*record).unknown02 = 0;
    (*record).unknown08 = 0x437c;

    for group in 0..5usize {
        for rank in 0..10usize {
            let slot = &mut (*record).rankScores[group][rank];
            slot.score = 1000000 - (rank as i32) * 100000;
            slot.active = 1;
            let name = b"--------\0";
            ptr::copy_nonoverlapping(
                name.as_ptr(),
                slot.playerName.as_mut_ptr(),
                name.len(),
            );
            slot.extra = 0;
            slot.status = 0;
        }
    }

    for index in 0..110usize {
        (*record).spellHistory[index].spellIndex = index as i32;
        (*record).spellHistory[index].difficulty = g_GameStatisticsRankKind[index] as i32;
    }
}
