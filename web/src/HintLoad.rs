// Port of HintLoad.cpp: hint script parser/loader (LoadHintFile and helpers).
// Shift-JIS text bytes are kept as raw bytes in fixed-size byte buffers, like
// the original char[4096] line/key/value buffers.

use core::ffi::c_void;

use crate::Hint::{
    g_HintAlignmentNames, g_HintBaseNames, ClearHintLists, HintEntryView, HintLinkView,
    HintNameValue, HintOwnerView,
};

fn hint_strlen(buf: &[u8]) -> usize {
    let mut i = 0;
    while i < buf.len() && buf[i] != 0 {
        i += 1;
    }
    i
}

fn hint_strchr(buf: &[u8], needle: u8) -> Option<usize> {
    let n = hint_strlen(buf);
    let mut i = 0;
    while i < n {
        if buf[i] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn hint_find_byte_from(file: &[u8], start: usize, needle: u8) -> Option<usize> {
    let mut i = start;
    while i < file.len() && file[i] != 0 {
        if file[i] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn hint_strcpy(dst: &mut [u8], src: &[u8]) {
    if dst.is_empty() {
        return;
    }
    let n = hint_strlen(src);
    let copyLen = n.min(dst.len() - 1);
    for i in 0..copyLen {
        dst[i] = src[i];
    }
    dst[copyLen] = 0;
}

fn hint_eq(buf: &[u8], expected: &[u8]) -> bool {
    let n = hint_strlen(buf);
    &buf[..n] == expected
}

// Target41A0A0. Shift the terminating NUL along with each leading byte.
fn HintTrimWhitespace(text: &mut [u8]) {
    if text.is_empty() {
        return;
    }
    loop {
        let first = text[0];
        if first == b' ' || first == b'\t' || first == b'\n' || first == b'\r' {
            let length = hint_strlen(text);
            let mut i = 0;
            while i < length {
                if i + 1 < text.len() {
                    text[i] = text[i + 1];
                } else {
                    text[i] = 0;
                }
                i += 1;
            }
        } else {
            break;
        }
    }
    let mut last = hint_strlen(text) as i32 - 1;
    while last >= 0 {
        let idx = last as usize;
        let b = text[idx];
        if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
            text[idx] = 0;
            last -= 1;
        } else {
            break;
        }
    }
}

// Target419F40. Unbounded input scans and uncapped final copy are native
// quirks; the port keeps the same scan/trim/comment rules on byte buffers.
fn HintReadLine(
    cursor: usize,
    file: &[u8],
    line: &mut [u8],
    remaining: &mut i32,
    capacity: usize,
) -> usize {
    let cap = capacity.min(line.len());
    for b in line[..cap].iter_mut() {
        *b = 0;
    }
    let mut cursor = cursor;
    while line[0] == 0 {
        let endN = hint_find_byte_from(file, cursor, b'\n');
        let endR = hint_find_byte_from(file, cursor, b'\r');
        let end = match endN {
            Some(pos) => Some(pos),
            None => endR,
        };
        match end {
            None => {
                let rem = if *remaining > 0 {
                    *remaining as usize
                } else {
                    0
                };
                let copyLen = rem.min(cap);
                let mut i = 0;
                while i < copyLen && cursor + i < file.len() {
                    line[i] = file[cursor + i];
                    i += 1;
                }
                *remaining = 0;
                break;
            }
            Some(endPos) => {
                let mut copySize = (endPos - cursor) as i32;
                if copySize >= cap as i32 - 1 {
                    copySize = cap as i32 - 1;
                }
                let mut i = 0;
                while i < copySize as usize && cursor + i < file.len() {
                    line[i] = file[cursor + i];
                    i += 1;
                }
                *remaining -= (endPos - cursor) as i32;
                cursor = endPos;
                while cursor < file.len()
                    && (file[cursor] == b'\n' || file[cursor] == b'\r')
                {
                    cursor += 1;
                    *remaining -= 1;
                }
                if let Some(comment) = hint_strchr(&line[..cap], b'#') {
                    let mut k = comment;
                    while k < cap {
                        line[k] = 0;
                        k += 1;
                    }
                }
                HintTrimWhitespace(&mut line[..cap]);
            }
        }
    }
    cursor
}

// Target41A050. A colonless directive does not reset the value buffer.
fn HintSplitLine(key: &mut [u8], value: &mut [u8], line: &[u8]) {
    hint_strcpy(key, line);
    if let Some(colon) = hint_strchr(key, b':') {
        let tailStart = colon + 1;
        let tailLen = hint_strlen(&key[tailStart..]);
        if !value.is_empty() {
            let copyLen = tailLen.min(value.len() - 1);
            let mut i = 0;
            while i < copyLen {
                value[i] = key[tailStart + i];
                i += 1;
            }
            value[copyLen] = 0;
        }
        key[colon] = 0;
        HintTrimWhitespace(key);
        HintTrimWhitespace(value);
    } else {
        HintTrimWhitespace(key);
    }
}

// Target4198C0. An unmatched token selects value zero.
fn HintLookupValue(name: &[u8], table: &[HintNameValue], count: usize) -> i32 {
    let n = hint_strlen(name);
    let nameBytes = &name[..n];
    let mut i = 0;
    while i < count && i < table.len() {
        if table[i].name.as_bytes() == nameBytes {
            return table[i].value;
        }
        i += 1;
    }
    0
}

fn hint_atol(buf: &[u8]) -> i32 {
    let n = hint_strlen(buf);
    let mut i = 0;
    while i < n
        && (buf[i] == b' ' || buf[i] == b'\t' || buf[i] == b'\n' || buf[i] == b'\r')
    {
        i += 1;
    }
    let mut sign: i64 = 1;
    if i < n && (buf[i] == b'-' || buf[i] == b'+') {
        if buf[i] == b'-' {
            sign = -1;
        }
        i += 1;
    }
    let mut value: i64 = 0;
    while i < n && buf[i].is_ascii_digit() {
        value = value.wrapping_mul(10).wrapping_add((buf[i] - b'0') as i64);
        i += 1;
    }
    (value.wrapping_mul(sign)) as i32
}

fn hint_atof(buf: &[u8]) -> f32 {
    let n = hint_strlen(buf);
    let mut i = 0;
    while i < n
        && (buf[i] == b' ' || buf[i] == b'\t' || buf[i] == b'\n' || buf[i] == b'\r')
    {
        i += 1;
    }
    let start = i;
    while i < n
        && (buf[i].is_ascii_digit()
            || buf[i] == b'+'
            || buf[i] == b'-'
            || buf[i] == b'.'
            || buf[i] == b'e'
            || buf[i] == b'E')
    {
        i += 1;
    }
    let text = core::str::from_utf8(&buf[start..i]).unwrap_or("");
    text.parse::<f32>().unwrap_or(0.0f32)
}

// Target419960: owner/path/mode on stack, RET 12.
pub unsafe fn LoadHintFile(owner: *mut HintOwnerView, path: &str, mode: i32) -> i32 {
    let mut remaining: i32 = 0;
    let mut file = match crate::FileSystem::OpenFile(path, Some(&mut remaining), 1) {
        Some(data) => data,
        None => return -1,
    };
    // Scanning helpers rely on a terminating NUL like the native buffer.
    file.push(0);

    let mut line = vec![0u8; 4096];
    let mut key = vec![0u8; 4096];
    let mut value = vec![0u8; 4096];
    let mut cursor: usize = 0;
    let mut stage: i32 = -1;
    let mut entries: i32 = 0;

    while remaining > 0 {
        cursor = HintReadLine(cursor, &file, &mut line, &mut remaining, 4096);
        // Both passes are present in the native outer loop.
        HintSplitLine(&mut key, &mut value, &line);
        HintSplitLine(&mut key, &mut value, &line);
        if hint_eq(&key, b"Version") {
            if !hint_eq(&value, b"0.0") {
                ClearHintLists(owner);
                break;
            }
        } else if hint_eq(&key, b"Stage") {
            stage = hint_atol(&value);
            entries = 0;
            if stage <= 0 || stage >= 8 {
                stage = -1;
            }
        } else if hint_eq(&key, b"StageEnd") {
            stage = -1;
        } else if hint_eq(&key, b"Tips") && stage > 0 {
            if entries >= 255 {
                stage = -1;
                continue;
            }
            let entryPtr = Box::into_raw(Box::new(HintEntryView::zeroed()));
            HintEntryView::construct_at(entryPtr);
            entries += 1;
            (*entryPtr).reserved18 = 0;
            if remaining > 0 {
                loop {
                    cursor =
                        HintReadLine(cursor, &file, &mut line, &mut remaining, 4096);
                    HintSplitLine(&mut key, &mut value, &line);
                    if hint_eq(&key, b"Pos") {
                        if let Some(comma) = hint_strchr(&value, b',') {
                            value[comma] = 0;
                            HintTrimWhitespace(&mut value);
                            HintTrimWhitespace(&mut value[comma + 1..]);
                            (*entryPtr).position.x = hint_atol(&value) as f32;
                            (*entryPtr).position.y =
                                hint_atol(&value[comma + 1..]) as f32;
                        }
                    } else if hint_eq(&key, b"Text") {
                        if let Some(firstQuote) = hint_strchr(&value, b'"') {
                            let start = firstQuote + 1;
                            let restLen = hint_strlen(&value[start..]);
                            let mut lastQuote: Option<usize> = None;
                            let mut i = 0;
                            while i < restLen {
                                if value[start + i] == b'"' {
                                    lastQuote = Some(start + i);
                                }
                                i += 1;
                            }
                            match lastQuote {
                                None => break,
                                Some(lastPos) => {
                                    value[lastPos] = 0;
                                    let len = hint_strlen(&value[start..]);
                                    let copyLen = len.min(65);
                                    let mut k = 0;
                                    while k < copyLen {
                                        (*entryPtr).text[k] = value[start + k];
                                        k += 1;
                                    }
                                }
                            }
                        }
                    } else if hint_eq(&key, b"Count") {
                        (*entryPtr).count = hint_atol(&value);
                    } else if hint_eq(&key, b"Time") {
                        (*entryPtr).time = hint_atol(&value);
                    } else if hint_eq(&key, b"Base") {
                        (*entryPtr).base =
                            HintLookupValue(&value, &g_HintBaseNames, 61);
                    } else if hint_eq(&key, b"Align") {
                        (*entryPtr).alignment =
                            HintLookupValue(&value, &g_HintAlignmentNames, 3);
                    } else if hint_eq(&key, b"Remain") {
                        (*entryPtr).remaining = hint_atol(&value);
                    } else if hint_eq(&key, b"Scale") {
                        let parsedScale = hint_atof(&value);
                        (*entryPtr).scale = parsedScale;
                        if parsedScale > 4.0f32 {
                            (*entryPtr).scale = 4.0f32;
                        } else if parsedScale < -4.0f32 {
                            (*entryPtr).scale = -4.0f32;
                        }
                    } else if hint_eq(&key, b"Color") {
                        if let Some(firstComma) = hint_strchr(&value, b',') {
                            value[firstComma] = 0;
                            let greenStart = firstComma + 1;
                            HintTrimWhitespace(&mut value);
                            (*entryPtr).set_red(hint_atol(&value) as u8);
                            let greenComma =
                                hint_strchr(&value[greenStart..], b',');
                            if let Some(relComma) = greenComma {
                                let secondComma = greenStart + relComma;
                                value[secondComma] = 0;
                                HintTrimWhitespace(&mut value[greenStart..]);
                                (*entryPtr)
                                    .set_green(hint_atol(&value[greenStart..]) as u8);
                                HintTrimWhitespace(&mut value[secondComma + 1..]);
                                (*entryPtr).set_blue(
                                    hint_atol(&value[secondComma + 1..]) as u8,
                                );
                            }
                        }
                    } else if hint_eq(&key, b"Alpha") {
                        (*entryPtr).set_alpha(hint_atol(&value) as u8);
                    } else if hint_eq(&key, b"End") {
                        break;
                    }
                    if remaining <= 0 {
                        break;
                    }
                }
            }
            // VC7.1 keeps this x87 expression live until the final float store.
            (*entryPtr).textWidth = (hint_strlen(&(*entryPtr).text) as f32)
                * (*entryPtr).scale
                * 7.5f32;
            (*owner).loadedStageLists[stage as usize]
                .Append(&mut (*entryPtr).link as *mut HintLinkView);
            if mode == 0 {
                let copyPtr = Box::into_raw(Box::new(HintEntryView::zeroed()));
                *copyPtr = *entryPtr;
                (*copyPtr).link.payload = copyPtr as *mut c_void;
                (*copyPtr).link.ClearLinks();
                (*owner).exportStageLists[stage as usize]
                    .Append(&mut (*copyPtr).link as *mut HintLinkView);
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buffer_with(bytes: &[u8], size: usize) -> Vec<u8> {
        let mut buf = vec![0u8; size];
        buf[..bytes.len()].copy_from_slice(bytes);
        buf
    }

    #[test]
    fn trim_whitespace_and_comments() {
        let mut buf = buffer_with(b"  hi \t\r\n", 32);
        HintTrimWhitespace(&mut buf);
        assert_eq!(hint_strlen(&buf), 2);
        assert_eq!(&buf[..2], b"hi");

        let mut spaces = buffer_with(b"   ", 16);
        HintTrimWhitespace(&mut spaces);
        assert_eq!(hint_strlen(&spaces), 0);
    }

    #[test]
    fn split_line_keeps_value_on_colonless_directive() {
        let mut key = vec![0u8; 64];
        let mut value = buffer_with(b"old", 64);
        let line = buffer_with(b"Tips", 64);
        HintSplitLine(&mut key, &mut value, &line);
        assert!(hint_eq(&key, b"Tips"));
        // Colonless directive does not reset the value buffer.
        assert!(hint_eq(&value, b"old"));

        let line2 = buffer_with(b"  Count : 42  ", 64);
        HintSplitLine(&mut key, &mut value, &line2);
        assert!(hint_eq(&key, b"Count"));
        assert!(hint_eq(&value, b"42"));
    }

    #[test]
    fn lookup_value_and_number_parsing() {
        let name = buffer_with(b"left", 16);
        assert_eq!(HintLookupValue(&name, &g_HintAlignmentNames, 3), 1);
        let unknown = buffer_with(b"nowhere", 16);
        assert_eq!(HintLookupValue(&unknown, &g_HintAlignmentNames, 3), 0);
        let base = buffer_with(b"boss_card_19", 32);
        assert_eq!(HintLookupValue(&base, &g_HintBaseNames, 61), 60);

        let neg = buffer_with(b" -123x", 16);
        assert_eq!(hint_atol(&neg), -123);
        let scale = buffer_with(b" 2.5", 16);
        assert_eq!(hint_atof(&scale), 2.5);
    }

    #[test]
    fn read_line_trims_comment_and_advances_cursor() {
        let file = buffer_with(b"Key : value # comment\r\nNext\r\n", 64);
        let mut remaining = 30i32;
        let mut line = vec![0u8; 64];
        let mut cursor = HintReadLine(0, &file, &mut line, &mut remaining, 64);
        assert!(hint_eq(&line, b"Key : value"));
        cursor = HintReadLine(cursor, &file, &mut line, &mut remaining, 64);
        assert!(hint_eq(&line, b"Next"));
        let _ = cursor;
    }
}
