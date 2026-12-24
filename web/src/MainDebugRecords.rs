// Port of MainDebugRecords.cpp.

use crate::Main::MainSupervisorView;

// C strncmp over byte slices: missing bytes are treated as NUL, and comparison
// stops at NUL or after n bytes.
fn strncmp_c(a: &[u8], b: &[u8], n: usize) -> i32 {
    let mut i = 0usize;
    while i < n {
        let ca = a.get(i).copied().unwrap_or(0);
        let cb = b.get(i).copied().unwrap_or(0);
        if ca != cb {
            return ca as i32 - cb as i32;
        }
        if ca == 0 {
            return 0;
        }
        i += 1;
    }
    0
}

fn skip_scanf_whitespace(bytes: &[u8], mut pos: usize) -> usize {
    while pos < bytes.len() {
        match bytes[pos] {
            b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c => pos += 1,
            _ => break,
        }
    }
    pos
}

// Parses one sscanf("%d")-style decimal integer.
fn parse_scanf_int(bytes: &[u8], pos: &mut usize) -> Option<i32> {
    let mut cursor = skip_scanf_whitespace(bytes, *pos);
    let mut negative = false;
    if cursor < bytes.len() && (bytes[cursor] == b'+' || bytes[cursor] == b'-') {
        negative = bytes[cursor] == b'-';
        cursor += 1;
    }
    let digits_start = cursor;
    let mut magnitude: i64 = 0;
    while cursor < bytes.len() && bytes[cursor].is_ascii_digit() {
        magnitude = magnitude * 10 + (bytes[cursor] - b'0') as i64;
        if magnitude > i32::MAX as i64 + 1 {
            magnitude = i32::MAX as i64 + 1;
        }
        cursor += 1;
    }
    if cursor == digits_start {
        return None;
    }
    *pos = cursor;
    let value = if negative { -magnitude } else { magnitude };
    Some(value.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
}

// sscanf(bytes, "%d %d", &first, &second) equivalent; returns None if either
// conversion fails (the original ignores sscanf's return value).
fn parse_two_ints(bytes: &[u8]) -> Option<(i32, i32)> {
    let mut pos = 0usize;
    let first = parse_scanf_int(bytes, &mut pos)?;
    let second = parse_scanf_int(bytes, &mut pos)?;
    Some((first, second))
}

impl MainSupervisorView {
    pub fn MatchDebugRecord(&mut self, name: &str, first: i32, second: i32) -> i32 {
        if self.buffer764.is_null() {
            return 0;
        }
        let remaining = self.bufferBytes760;
        if strncmp_c(name.as_bytes(), b"debug", 5) == 0 {
            return 0;
        }
        // The target explicitly compares its fixed "0100a" build-version text
        // with "debug" for six bytes, independently of the incoming name.
        if strncmp_c(b"0100a", b"debug", 6) == 0 {
            return 0;
        }

        let bytes = unsafe {
            core::slice::from_raw_parts(self.buffer764 as *const u8, remaining as usize)
        };
        let mut cursor = 0usize;
        while cursor < bytes.len() {
            let line = &bytes[cursor..];
            if strncmp_c(name.as_bytes(), line, 5) == 0 {
                let parse_start = cursor.saturating_add(6);
                let parse_slice = if parse_start <= bytes.len() {
                    &bytes[parse_start..]
                } else {
                    &[]
                };
                if let Some((parsed_first, parsed_second)) = parse_two_ints(parse_slice) {
                    if parsed_first == first && parsed_second == second {
                        return 0;
                    }
                }
            }
            let newline_offset = match line.iter().position(|&byte| byte == b'\n') {
                Some(offset) => offset,
                // The original computes strchr(...)+1 without checking for NULL;
                // stop safely instead of reading past the remaining buffer.
                None => break,
            };
            cursor += newline_offset + 1;
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::c_void;

    fn supervisor_with_buffer(buffer: &mut [u8]) -> MainSupervisorView {
        let mut supervisor = MainSupervisorView::zeroed();
        supervisor.buffer764 = buffer.as_mut_ptr() as *mut c_void;
        supervisor.bufferBytes760 = buffer.len() as u32;
        supervisor
    }

    #[test]
    fn match_debug_record_null_buffer_returns_zero() {
        let mut supervisor = MainSupervisorView::zeroed();
        assert_eq!(supervisor.MatchDebugRecord("alpha", 1, 2), 0);
    }

    #[test]
    fn match_debug_record_debug_name_returns_zero() {
        let mut buffer = *b"alpha 1 2\n";
        let mut supervisor = supervisor_with_buffer(&mut buffer);
        assert_eq!(supervisor.MatchDebugRecord("debug", 1, 2), 0);
        assert_eq!(supervisor.MatchDebugRecord("debug-extra", 9, 9), 0);
    }

    #[test]
    fn match_debug_record_finds_lines_and_ints() {
        let mut buffer = *b"alpha 12 34\nbravo -5 7\n";
        let mut supervisor = supervisor_with_buffer(&mut buffer);

        assert_eq!(supervisor.MatchDebugRecord("alpha", 12, 34), 0);
        assert_eq!(supervisor.MatchDebugRecord("alphax", 12, 34), 0);
        assert_eq!(supervisor.MatchDebugRecord("alpha", 12, 35), -1);
        assert_eq!(supervisor.MatchDebugRecord("bravo", -5, 7), 0);
        assert_eq!(supervisor.MatchDebugRecord("charl", 0, 0), -1);
        assert_eq!(supervisor.MatchDebugRecord("alpha", 0, 0), -1);
    }

    #[test]
    fn match_debug_record_empty_and_unterminated_buffers() {
        let mut dummy = [0u8; 1];
        let mut supervisor = supervisor_with_buffer(&mut dummy);
        supervisor.bufferBytes760 = 0;
        assert_eq!(supervisor.MatchDebugRecord("alpha", 0, 0), -1);

        let mut no_newline = *b"alpha 1 2";
        let mut supervisor = supervisor_with_buffer(&mut no_newline);
        assert_eq!(supervisor.MatchDebugRecord("alpha", 1, 2), 0);
        assert_eq!(supervisor.MatchDebugRecord("beta", 1, 2), -1);
    }
}
