// Port of GameStatisticsRankCount.cpp.

// Original signed 110-entry rank-kind table read beginning at 0x004743C0
// (ProductData.asm). This is the canonical definition; both
// GameStatisticsRecordDefaults.cpp and this file share it.
pub static mut g_GameStatisticsRankKind: [i8; 110] = [
    2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2,
    3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 1, 2, 3, 0, 1, 2, 3, 0,
    1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1,
    2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4,
];

// Original 0x004088C0..0x0040890A: count occurrences of one signed rank kind
// across the 22 five-byte records.
pub unsafe fn CountGameStatisticsRankKind(_unused: i32, kind: i32) -> i32 {
    let mut count = 0;
    let mut index = 0usize;
    loop {
        if g_GameStatisticsRankKind[index] as i32 == kind {
            count += 1;
        }
        if g_GameStatisticsRankKind[index + 1] as i32 == kind {
            count += 1;
        }
        if g_GameStatisticsRankKind[index + 2] as i32 == kind {
            count += 1;
        }
        if g_GameStatisticsRankKind[index + 3] as i32 == kind {
            count += 1;
        }
        if g_GameStatisticsRankKind[index + 4] as i32 == kind {
            count += 1;
        }
        index += 5;
        if index >= 110 {
            break;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_kind_counts_match_table() {
        unsafe {
            // 110 entries: kind 0..3 fill most, with a trailing run of 4s.
            assert_eq!(g_GameStatisticsRankKind.len(), 110);
            let total = CountGameStatisticsRankKind(0, 0)
                + CountGameStatisticsRankKind(0, 1)
                + CountGameStatisticsRankKind(0, 2)
                + CountGameStatisticsRankKind(0, 3)
                + CountGameStatisticsRankKind(0, 4);
            assert_eq!(total, 110);
        }
    }
}
