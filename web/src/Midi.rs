// Port of Midi.hpp + Midi.cpp (WinMM MIDI file parser / playback scheduler).
//
// Platform note (web): WinMM midiOut*/time* calls are no-op shims in
// Platform.rs (TODO(WebAudio/WebMIDI)). The parser, track scheduler, tempo
// handling, loop markers and fade state machine are ported verbatim.
// C++ raw byte pointers inside tracks are represented as byte offsets into
// Vec<u8>; fileData and tracks use Vec/Option per Rust porting rules.

use core::ptr::null_mut;

use crate::Platform::{self, HMIDIOUT, MIDIHDR, MMSYSERR_NOERROR};

#[derive(Clone)]
pub struct MidiTrackView {
    pub active: i32,
    pub nextEventTick: i32,
    pub dataSize: u32,
    pub runningStatus: u8,
    pub unknown00D: [u8; 3],
    pub data: Vec<u8>,
    // Byte offsets into `data` (replace unsigned char *cursor/loopCursor).
    pub cursor: usize,
    pub loopCursor: usize,
    pub loopEventTick: i32,
}

impl MidiTrackView {
    pub fn new() -> Self {
        Self {
            active: 0,
            nextEventTick: 0,
            dataSize: 0,
            runningStatus: 0,
            unknown00D: [0; 3],
            data: Vec::new(),
            cursor: 0,
            loopCursor: 0,
            loopEventTick: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MidiChannelView {
    pub heldNotes: [u8; 16],
    pub program: u8,
    pub bank: u8,
    pub pan: u8,
    pub reverb: u8,
    pub chorus: u8,
    pub volume: u8,
    pub scaledVolume: u8,
}

impl MidiChannelView {
    pub const fn new() -> Self {
        Self {
            heldNotes: [0; 16],
            program: 0,
            bank: 0,
            pan: 0,
            reverb: 0,
            chorus: 0,
            volume: 0,
            scaledVolume: 0,
        }
    }
}

// The 0x10-byte base keeps the timer fields in the same relationship as the
// original layout (without the vtable pointer).
pub struct MidiTimerView {
    pub timerId: u32,
    pub timerPeriod: u32,
    pub timerOpaque0C: u32,
}

impl MidiTimerView {
    pub fn new() -> Self {
        Self {
            timerId: 0,
            timerPeriod: 0,
            timerOpaque0C: 0,
        }
    }

    pub fn StopTimer(&mut self) {
        if self.timerId != 0 {
            Platform::timeKillEvent(self.timerId);
        }
        Platform::timeEndPeriod(self.timerPeriod);
        self.timerId = 0;
    }

    pub fn Tick(&mut self) {}
}

impl Drop for MidiTimerView {
    fn drop(&mut self) {
        self.StopTimer();
        Platform::timeEndPeriod(self.timerPeriod);
    }
}

pub struct MidiOutputView {
    pub timer: MidiTimerView,
    pub activeFileIndex: i32,
    pub pendingLongHeaders: [*mut MIDIHDR; 32],
    pub pendingLongHeaderIndex: i32,
    pub fileData: [Option<Vec<u8>>; 32],
    pub trackCount: i32,
    pub unknown11C: i32,
    pub ticksPerQuarterNote: i32,
    pub tempoMicroseconds: i32,
    pub elapsedTimerTicks: u64,
    pub eventTickBase: u64,
    pub tracks: Option<Vec<MidiTrackView>>,
    pub outputHandle: HMIDIOUT,
    pub unknown140: [u8; 0x14],
    pub channels: [MidiChannelView; 16],
    pub transpose: i8,
    pub unknown2C5: [u8; 3],
    pub fadeVolume: f32,
    pub fadeStep: i32,
    pub unknown2D0: i32,
    pub suppressVolumeUpdates: i32,
    pub unknown2D8: i32,
    pub resetState2DC: i32,
    pub fadeActive: i32,
    pub fadeDuration: i32,
    pub fadePosition: i32,
    pub loopTempoMicroseconds: i32,
    pub loopElapsedTimerTicks: u64,
    pub loopEventTickBase: u64,
}

impl MidiOutputView {
    pub fn new() -> Self {
        Self {
            timer: MidiTimerView::new(),
            activeFileIndex: 0,
            pendingLongHeaders: [null_mut(); 32],
            pendingLongHeaderIndex: 0,
            fileData: core::array::from_fn(|_| None),
            trackCount: 0,
            unknown11C: 0,
            ticksPerQuarterNote: 0,
            tempoMicroseconds: 0,
            elapsedTimerTicks: 0,
            eventTickBase: 0,
            tracks: None,
            outputHandle: 0,
            unknown140: [0; 0x14],
            channels: [MidiChannelView::new(); 16],
            transpose: 0,
            unknown2C5: [0; 3],
            fadeVolume: 0.0,
            fadeStep: 0,
            unknown2D0: 0,
            suppressVolumeUpdates: 0,
            unknown2D8: 0,
            resetState2DC: 0,
            fadeActive: 0,
            fadeDuration: 0,
            fadePosition: 0,
            loopTempoMicroseconds: 0,
            loopElapsedTimerTicks: 0,
            loopEventTickBase: 0,
        }
    }

    pub fn StopTimer(&mut self) {
        self.timer.StopTimer();
    }

    // Target43AA60..43AACA.
    pub fn ReleaseTracks(&mut self) {
        if let Some(tracks) = self.tracks.as_mut() {
            for track in tracks.iter_mut() {
                track.data.clear();
            }
        }
        self.tracks = None;
        self.trackCount = 0;
    }

    // Target 0x0043AAD0 parses the MIDI buffer already loaded into the slot.
    pub fn LoadTrackFile(&mut self, fileIndex: i32) -> i32 {
        self.ReleaseTracks();
        let index = fileIndex as usize;
        let data = match self.fileData.get(index).and_then(|entry| entry.as_ref()) {
            Some(data) => data.clone(),
            None => return -1,
        };
        if data.len() < 8 {
            return -1;
        }
        let mut cursor: usize = 0;
        let chunkLength = u32::from_le_bytes([
            data[cursor + 4],
            data[cursor + 5],
            data[cursor + 6],
            data[cursor + 7],
        ]);
        cursor += 8;
        let size = MidiSwap32(chunkLength);
        if cursor + 6 > data.len() {
            return -1;
        }
        let format = MidiSwap16(u16::from_le_bytes([data[cursor], data[cursor + 1]]));
        let trackCountValue =
            MidiSwap16(u16::from_le_bytes([data[cursor + 2], data[cursor + 3]]));
        let division = MidiSwap16(u16::from_le_bytes([data[cursor + 4], data[cursor + 5]]));
        cursor = cursor.saturating_add(size as usize);
        self.unknown11C = format as i32;
        self.ticksPerQuarterNote = division as i32;
        self.trackCount = trackCountValue as i32;

        let mut tracks: Vec<MidiTrackView> = Vec::new();
        let wanted = self.trackCount.max(0) as usize;
        for _ in 0..wanted {
            if cursor + 8 > data.len() {
                break;
            }
            let trackHeader = cursor;
            cursor += 8;
            let nativeLength = u32::from_le_bytes([
                data[trackHeader + 4],
                data[trackHeader + 5],
                data[trackHeader + 6],
                data[trackHeader + 7],
            ]);
            let size = MidiSwap32(nativeLength);
            let mut track = MidiTrackView::new();
            track.dataSize = size;
            let end = cursor.saturating_add(size as usize).min(data.len());
            track.data = data[cursor..end].to_vec();
            track.active = 1;
            cursor = cursor.saturating_add(size as usize);
            tracks.push(track);
        }
        while tracks.len() < wanted {
            tracks.push(MidiTrackView::new());
        }
        self.tracks = Some(tracks);
        self.activeFileIndex = fileIndex;
        self.tempoMicroseconds = 1000000;
        0
    }

    pub fn UnprepareHeader(&mut self, header: *mut MIDIHDR) -> i32 {
        if header.is_null() {
            return -1;
        }
        for i in 0..32usize {
            if self.pendingLongHeaders[i] == header {
                self.pendingLongHeaders[i] = null_mut();
                Platform::midiOutUnprepareHeader(
                    self.outputHandle,
                    header,
                    core::mem::size_of::<MIDIHDR>() as u32,
                );
                unsafe {
                    if !(*header).lpData.is_null() {
                        let len = (*header).dwBufferLength as usize;
                        if len > 0 {
                            let slice = core::ptr::slice_from_raw_parts_mut(
                                (*header).lpData as *mut u8,
                                len,
                            );
                            drop(Box::from_raw(slice));
                        }
                        (*header).lpData = null_mut();
                    }
                    drop(Box::from_raw(header));
                }
                return 0;
            }
        }
        -1
    }

    pub fn StopPlayback(&mut self) -> i32 {
        if self.tracks.is_none() {
            return -1;
        }
        for i in 0..32usize {
            let header = self.pendingLongHeaders[i];
            if !header.is_null() {
                self.UnprepareHeader(header);
            }
        }
        if self.timer.timerId != 0 {
            Platform::timeKillEvent(self.timer.timerId);
        }
        Platform::timeEndPeriod(self.timer.timerPeriod);
        self.timer.timerId = 0;

        if self.outputHandle != 0 {
            Platform::midiOutReset(self.outputHandle);
            Platform::midiOutClose(self.outputHandle);
            self.outputHandle = 0;
        }
        self.activeFileIndex = -1;
        0
    }

    // TH10 0x0043ACE0.
    pub fn ResetTracks(&mut self) {
        self.fadeVolume = 1.0f32;
        self.resetState2DC = 0;
        self.fadeActive = 0;
        self.elapsedTimerTicks = 0;
        self.eventTickBase = 0;
        if let Some(tracks) = self.tracks.as_mut() {
            for track in tracks.iter_mut() {
                track.cursor = 0;
                track.loopCursor = 0;
                track.active = 1;
                track.nextEventTick =
                    MidiReadVariableLength(&track.data, &mut track.cursor) as i32;
            }
        }
    }

    // TH10 0x0043B7A0.
    pub fn ApplyChannelVolumes(&mut self, adjustment: i32) {
        if self.suppressVolumeUpdates != 0 {
            return;
        }
        for channel in 0..16usize {
            let status = (channel as u8).wrapping_add(0xb0);
            let mut value = (self.channels[channel].volume as f32 * self.fadeVolume) as i32;
            value = ((value as u32).wrapping_add(adjustment as u32)) as i32;
            if value < 0 {
                value = 0;
            } else if value > 127 {
                value = 127;
            }
            if self.outputHandle != 0 {
                let message: u32 =
                    (status as u32) | (7u32 << 8) | (((value as u32) & 0xff) << 16);
                Platform::midiOutShortMsg(self.outputHandle, message);
            }
        }
    }

    // TH10 0x0043AF30. The vtable holds this ECX-receiver timer callback.
    pub unsafe fn Tick(&mut self) {
        let this = self as *mut MidiOutputView;
        let mut anyActive = 0i32;
        let eventTime = midi_event_time(
            (*this).eventTickBase,
            (*this).ticksPerQuarterNote,
            (*this).elapsedTimerTicks,
            (*this).tempoMicroseconds,
        );
        let _ = eventTime;
        if (*this).fadeActive != 0 {
            if (*this).fadePosition < (*this).fadeDuration {
                let level =
                    1.0f32 - (*this).fadePosition as f32 / (*this).fadeDuration as f32;
                (*this).fadeVolume = level;
                let step = (level * 128.0f32) as i32;
                if step != (*this).fadeStep {
                    (*this).ApplyChannelVolumes(0);
                }
                (*this).fadeStep = ((*this).fadeVolume * 128.0f32) as i32;
                (*this).fadePosition += 1;
            } else {
                (*this).fadeVolume = 0.0f32;
                return;
            }
        }

        let trackCount = (*this).trackCount;
        for i in 0..trackCount.max(0) as usize {
            let active = (&(*this).tracks)
                .as_ref()
                .and_then(|tracks| tracks.get(i))
                .map(|track| track.active)
                .unwrap_or(0);
            if active != 0 {
                anyActive = 1;
                loop {
                    let trackActive = (&(*this).tracks)
                        .as_ref()
                        .and_then(|tracks| tracks.get(i))
                        .map(|track| track.active)
                        .unwrap_or(0);
                    if trackActive == 0 {
                        break;
                    }
                    let nextEvent = (&(*this).tracks)
                        .as_ref()
                        .and_then(|tracks| tracks.get(i))
                        .map(|track| track.nextEventTick)
                        .unwrap_or(0);
                    let currentEventTime = midi_event_time(
                        (*this).eventTickBase,
                        (*this).ticksPerQuarterNote,
                        (*this).elapsedTimerTicks,
                        (*this).tempoMicroseconds,
                    );
                    if (nextEvent as i64 as u64) <= currentEventTime {
                        let trackPtr: *mut MidiTrackView = match (&mut (*this).tracks)
                            .as_mut()
                            .and_then(|tracks| tracks.get_mut(i))
                        {
                            Some(track) => track as *mut MidiTrackView,
                            None => break,
                        };
                        MidiOutputView::ProcessEvent(this, trackPtr);
                        continue;
                    }
                    break;
                }
            }
        }
        (*this).elapsedTimerTicks = (*this).elapsedTimerTicks.wrapping_add(1);
        if anyActive == 0 {
            (*this).ResetTracks();
        }
    }

    // TH10 0x0043B110.
    pub unsafe fn ProcessEvent(output: *mut MidiOutputView, track: *mut MidiTrackView) {
        let mut data1: u8 = 0;
        let mut data2: u8 = 0;
        let mut status = midi_peek(track);
        if status < 0x80 {
            status = (*track).runningStatus;
        } else {
            (*track).cursor = (*track).cursor.saturating_add(1);
        }

        let channel = (status & 0x0f) as usize;
        let eventType = status & 0xf0;

        match eventType {
            0xf0 => {
                if status == 0xf0 {
                    let pendingIndex =
                        ((*output).pendingLongHeaderIndex as usize) % 32;
                    let oldHeader = (*output).pendingLongHeaders[pendingIndex];
                    if !oldHeader.is_null() {
                        (*output).UnprepareHeader(oldHeader);
                    }
                    let header = Box::into_raw(Box::new(MIDIHDR::new()));
                    (*output).pendingLongHeaders[pendingIndex] = header;
                    let header = (*output).pendingLongHeaders[pendingIndex];
                    let length =
                        MidiReadVariableLength(&(*track).data, &mut (*track).cursor) as i32;
                    let bufferLength = (length as u32).wrapping_add(1);
                    let mut payload = vec![0u8; bufferLength as usize].into_boxed_slice();
                    if !payload.is_empty() {
                        payload[0] = 0xf0;
                    }
                    (*header).dwFlags = 0;
                    (*header).dwBufferLength = bufferLength;
                    for i in 0..length.max(0) as usize {
                        let byte = midi_read_byte(track);
                        if i + 1 < payload.len() {
                            payload[i + 1] = byte;
                        }
                    }
                    (*header).lpData = payload.as_mut_ptr() as *mut i8;
                    let _ = Box::into_raw(payload);
                    if MidiLongMessageRefused((*output).outputHandle, header) {
                        if !(*header).lpData.is_null() {
                            let len = (*header).dwBufferLength as usize;
                            if len > 0 {
                                let slice = core::ptr::slice_from_raw_parts_mut(
                                    (*header).lpData as *mut u8,
                                    len,
                                );
                                drop(Box::from_raw(slice));
                            }
                            (*header).lpData = null_mut();
                        }
                        drop(Box::from_raw(header));
                        (*output).pendingLongHeaders[pendingIndex] = null_mut();
                    }
                    (*output).pendingLongHeaderIndex =
                        ((*output).pendingLongHeaderIndex + 1) % 32;
                } else if status == 0xff {
                    let meta = midi_read_byte(track);
                    let length =
                        MidiReadVariableLength(&(*track).data, &mut (*track).cursor) as i32;
                    if meta == 0x2f {
                        (*track).active = 0;
                        return;
                    }
                    if meta == 0x51 {
                        let delta = midi_event_delta(
                            (*output).ticksPerQuarterNote,
                            (*output).elapsedTimerTicks,
                            (*output).tempoMicroseconds,
                        );
                        (*output).eventTickBase = (*output).eventTickBase.wrapping_add(delta);
                        (*output).elapsedTimerTicks = 0;
                        (*output).tempoMicroseconds = 0;
                        for _ in 0..length.max(0) as usize {
                            let byte = midi_read_byte(track) as u32;
                            (*output).tempoMicroseconds = ((*output).tempoMicroseconds as u32)
                                .wrapping_mul(0x101)
                                .wrapping_add(byte)
                                as i32;
                        }
                    } else {
                        (*track).cursor =
                            (*track).cursor.saturating_add(length.max(0) as usize);
                    }
                }
            }
            0x80 | 0x90 | 0xa0 | 0xb0 | 0xe0 => {
                data1 = midi_read_byte(track);
                data2 = midi_read_byte(track);
            }
            0xc0 | 0xd0 => {
                data1 = midi_read_byte(track);
                data2 = 0;
            }
            _ => {}
        }

        match eventType {
            0x90 => {
                if data2 != 0 {
                    data1 = data1.wrapping_add((*output).transpose as u8);
                    let noteIndex = (data1 >> 3) as usize;
                    if noteIndex < 16 {
                        (*output).channels[channel].heldNotes[noteIndex] |=
                            1u8 << (data1 & 7);
                    }
                } else {
                    data1 = data1.wrapping_add((*output).transpose as u8);
                    let noteIndex = (data1 >> 3) as usize;
                    if noteIndex < 16 {
                        (*output).channels[channel].heldNotes[noteIndex] &=
                            !(1u8 << (data1 & 7));
                    }
                }
            }
            0x80 => {
                data1 = data1.wrapping_add((*output).transpose as u8);
                let noteIndex = (data1 >> 3) as usize;
                if noteIndex < 16 {
                    (*output).channels[channel].heldNotes[noteIndex] &=
                        !(1u8 << (data1 & 7));
                }
            }
            0xc0 => {
                (*output).channels[channel].program = data1;
            }
            0xb0 => match data1 {
                0 => {
                    (*output).channels[channel].bank = data2;
                }
                7 => {
                    (*output).channels[channel].volume = data2;
                    let mut volume =
                        (data2 as f32 * (*output).fadeVolume) as i32;
                    if volume < 0 {
                        volume = 0;
                    } else if volume > 127 {
                        volume = 127;
                    }
                    (*output).channels[channel].scaledVolume = volume as u8;
                    data2 = volume as u8;
                }
                91 => {
                    (*output).channels[channel].reverb = data2;
                }
                93 => {
                    (*output).channels[channel].chorus = data2;
                }
                10 => {
                    (*output).channels[channel].pan = data2;
                }
                2 => {
                    if let Some(tracks) = (&mut (*output).tracks).as_mut() {
                        for saved in tracks.iter_mut() {
                            saved.loopCursor = saved.cursor;
                            saved.loopEventTick = saved.nextEventTick;
                        }
                    }
                    (*output).loopTempoMicroseconds = (*output).tempoMicroseconds;
                    (*output).loopElapsedTimerTicks = (*output).elapsedTimerTicks;
                    (*output).loopEventTickBase = (*output).eventTickBase;
                }
                4 => {
                    if let Some(tracks) = (&mut (*output).tracks).as_mut() {
                        for saved in tracks.iter_mut() {
                            saved.cursor = saved.loopCursor;
                            saved.nextEventTick = saved.loopEventTick;
                        }
                    }
                    (*output).tempoMicroseconds = (*output).loopTempoMicroseconds;
                    (*output).elapsedTimerTicks = (*output).loopElapsedTimerTicks;
                    (*output).eventTickBase = (*output).loopEventTickBase;
                }
                _ => {}
            },
            _ => {}
        }

        if status < 0xf0 {
            MidiSendShortMessage((*output).outputHandle, status, data1, data2);
        }
        (*track).runningStatus = status;
        let delta = MidiReadVariableLength(&(*track).data, &mut (*track).cursor);
        (*track).nextEventTick = ((*track).nextEventTick as u32).wrapping_add(delta) as i32;
    }
}

impl Drop for MidiOutputView {
    fn drop(&mut self) {
        let _ = self.StopPlayback();
        self.ReleaseTracks();
        for i in 0..32usize {
            self.fileData[i] = None;
        }
        if self.outputHandle != 0 {
            Platform::midiOutReset(self.outputHandle);
            Platform::midiOutClose(self.outputHandle);
            self.outputHandle = 0;
        }
    }
}

// ---------------------------------------------------------------------------
// Free helpers
// ---------------------------------------------------------------------------

pub fn MidiSwap32(value: u32) -> u32 {
    value.swap_bytes()
}

pub fn MidiSwap16(value: u16) -> u16 {
    value.swap_bytes()
}

pub fn MidiReadVariableLength(data: &[u8], cursor: &mut usize) -> u32 {
    let mut value: u32 = 0;
    loop {
        let byte = data.get(*cursor).copied().unwrap_or(0);
        *cursor = cursor.saturating_add(1);
        value = (value << 7).wrapping_add((byte & 0x7f) as u32);
        if (byte & 0x80) == 0 {
            break;
        }
    }
    value
}

fn midi_event_delta(ticksPerQuarterNote: i32, elapsedTimerTicks: u64, tempoMicroseconds: i32) -> u64 {
    let divisor = tempoMicroseconds as i64 as u64;
    if divisor == 0 {
        return 0;
    }
    ((ticksPerQuarterNote as i64 as u64)
        .wrapping_mul(elapsedTimerTicks)
        .wrapping_mul(1000))
        / divisor
}

fn midi_event_time(
    eventTickBase: u64,
    ticksPerQuarterNote: i32,
    elapsedTimerTicks: u64,
    tempoMicroseconds: i32,
) -> u64 {
    eventTickBase.wrapping_add(midi_event_delta(
        ticksPerQuarterNote,
        elapsedTimerTicks,
        tempoMicroseconds,
    ))
}

unsafe fn midi_peek(track: *mut MidiTrackView) -> u8 {
    (&(*track).data)
        .get((*track).cursor)
        .copied()
        .unwrap_or(0)
}

unsafe fn midi_read_byte(track: *mut MidiTrackView) -> u8 {
    let byte = midi_peek(track);
    (*track).cursor = (*track).cursor.saturating_add(1);
    byte
}

fn MidiLongMessageRefused(handle: HMIDIOUT, header: *mut MIDIHDR) -> bool {
    if handle == 0 {
        return false;
    }
    let size = core::mem::size_of::<MIDIHDR>() as u32;
    if Platform::midiOutPrepareHeader(handle, header, size) != MMSYSERR_NOERROR {
        return true;
    }
    Platform::midiOutLongMsg(handle, header, size) != MMSYSERR_NOERROR
}

fn MidiSendShortMessage(handle: HMIDIOUT, status: u8, data1: u8, data2: u8) {
    if handle == 0 {
        return;
    }
    let message: u32 = (status as u32) | ((data1 as u32) << 8) | ((data2 as u32) << 16);
    Platform::midiOutShortMsg(handle, message);
}

// Main.cpp / MainLifecycle.cpp call-site wrappers.
pub unsafe fn MidiTimerView_StopTimer(timer: *mut MidiTimerView) {
    if !timer.is_null() {
        (*timer).StopTimer();
    }
}

pub unsafe fn MidiOutputView_UnprepareHeader(owner: *mut MidiOutputView, header: *mut MIDIHDR) {
    if !owner.is_null() {
        (*owner).UnprepareHeader(header);
    }
}

pub unsafe fn MidiOutputView_StopPlayback(owner: *mut MidiOutputView) {
    if !owner.is_null() {
        (*owner).StopPlayback();
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn build_midi(track_data: &[u8], division: u16) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"MThd");
        out.extend_from_slice(&6u32.to_be_bytes());
        out.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(&1u16.to_be_bytes());
        out.extend_from_slice(&division.to_be_bytes());
        out.extend_from_slice(b"MTrk");
        out.extend_from_slice(&(track_data.len() as u32).to_be_bytes());
        out.extend_from_slice(track_data);
        out
    }

    #[test]
    fn read_variable_length_values() {
        let mut cursor = 0usize;
        let data = [0x00u8, 0x7f, 0x81, 0x00, 0xff, 0x7f];
        assert_eq!(MidiReadVariableLength(&data, &mut cursor), 0);
        assert_eq!(cursor, 1);
        assert_eq!(MidiReadVariableLength(&data, &mut cursor), 0x7f);
        assert_eq!(cursor, 2);
        assert_eq!(MidiReadVariableLength(&data, &mut cursor), 0x80);
        assert_eq!(cursor, 4);
        assert_eq!(MidiReadVariableLength(&data, &mut cursor), 0x3fff);
        assert_eq!(cursor, 6);
    }

    #[test]
    fn swap_helpers_reverse_bytes() {
        assert_eq!(MidiSwap32(0x01020304), 0x04030201);
        assert_eq!(MidiSwap16(0x0102), 0x0201);
    }

    #[test]
    fn load_track_file_parses_header_and_track() {
        let track = [0x00u8, 0xff, 0x2f, 0x00];
        let midi = build_midi(&track, 96);
        let mut output = MidiOutputView::new();
        output.fileData[0] = Some(midi);
        assert_eq!(output.LoadTrackFile(0), 0);
        assert_eq!(output.unknown11C, 0);
        assert_eq!(output.trackCount, 1);
        assert_eq!(output.ticksPerQuarterNote, 96);
        assert_eq!(output.activeFileIndex, 0);
        assert_eq!(output.tempoMicroseconds, 1000000);
        let tracks = output.tracks.as_ref().unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].dataSize, 4);
        assert_eq!(tracks[0].data, track);
        assert_eq!(tracks[0].active, 1);
        // Missing file slot fails.
        assert_eq!(output.LoadTrackFile(5), -1);
        assert!(output.tracks.is_none());
    }

    #[test]
    fn process_event_updates_channel_state_and_meta_end() {
        let track_data = [
            0x00u8, 0x90, 0x3c, 0x40, // note on C4
            0x00, 0xc0, 0x05, // program 5
            0x00, 0xb0, 0x07, 0x64, // volume 100
            0x00, 0xff, 0x2f, 0x00, // end of track
        ];
        let midi = build_midi(&track_data, 96);
        let mut output = MidiOutputView::new();
        output.fileData[0] = Some(midi);
        assert_eq!(output.LoadTrackFile(0), 0);
        output.ResetTracks();
        unsafe {
            let outPtr = &mut output as *mut MidiOutputView;
            let trackPtr = output
                .tracks
                .as_mut()
                .unwrap()
                .as_mut_ptr();
            // Note on.
            MidiOutputView::ProcessEvent(outPtr, trackPtr);
            assert_eq!(output.channels[0].heldNotes[0x3c >> 3], 1 << (0x3c & 7));
            // Program change.
            MidiOutputView::ProcessEvent(outPtr, trackPtr);
            assert_eq!(output.channels[0].program, 5);
            // Volume.
            MidiOutputView::ProcessEvent(outPtr, trackPtr);
            assert_eq!(output.channels[0].volume, 100);
            assert_eq!(output.channels[0].scaledVolume, 100);
            // End of track.
            MidiOutputView::ProcessEvent(outPtr, trackPtr);
            assert_eq!((*trackPtr).active, 0);
        }
    }

    #[test]
    fn tick_schedules_events_and_tempo_meta() {
        // Tempo meta 0x51 payload 0x07A120 = 500000 us, then note on, end.
        let track_data = [
            0x00u8, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20, // tempo
            0x00, 0x90, 0x3c, 0x40, // note on
            0x00, 0x80, 0x3c, 0x00, // note off
            0x00, 0xff, 0x2f, 0x00, // end
        ];
        let midi = build_midi(&track_data, 96);
        let mut output = MidiOutputView::new();
        output.fileData[0] = Some(midi);
        assert_eq!(output.LoadTrackFile(0), 0);
        output.ResetTracks();
        unsafe {
            output.Tick();
        }
        // Target tempo meta recurrence uses IMUL 0x101 per byte:
        // ((7 * 0x101 + 0xA1) * 0x101 + 0x20) = 503752, not 500000.
        assert_eq!(output.tempoMicroseconds, 503752);
        assert_eq!(output.channels[0].heldNotes[0x3c >> 3] & (1 << (0x3c & 7)), 0);
        assert_eq!(output.tracks.as_ref().unwrap()[0].active, 0);
        assert_eq!(output.elapsedTimerTicks, 1);
    }

    #[test]
    fn fade_tick_scales_channel_volume_and_stops() {
        let mut output = MidiOutputView::new();
        let mut track = MidiTrackView::new();
        track.active = 1;
        track.nextEventTick = i32::MAX;
        output.tracks = Some(vec![track]);
        output.trackCount = 1;
        output.fadeVolume = 1.0;
        output.fadeActive = 1;
        output.fadeDuration = 2;
        output.fadePosition = 0;
        output.channels[0].volume = 100;
        unsafe {
            output.Tick();
            assert_eq!(output.fadePosition, 1);
            assert_eq!(output.fadeVolume, 1.0);
            assert_eq!(output.fadeStep, 128);
            output.Tick();
            assert_eq!(output.fadePosition, 2);
            assert_eq!(output.fadeVolume, 0.5);
            assert_eq!(output.fadeStep, 64);
            let elapsed = output.elapsedTimerTicks;
            output.Tick();
            assert_eq!(output.fadeVolume, 0.0);
            assert_eq!(output.elapsedTimerTicks, elapsed);
        }
    }

    #[test]
    fn loop_markers_save_and_restore_cursors() {
        let track_data = [
            0x00u8, 0xb0, 0x02, 0x00, // CC2 loop start
            0x00, 0xb0, 0x04, 0x00, // CC4 loop end
            0x00, 0xff, 0x2f, 0x00,
        ];
        let midi = build_midi(&track_data, 96);
        let mut output = MidiOutputView::new();
        output.fileData[0] = Some(midi);
        assert_eq!(output.LoadTrackFile(0), 0);
        output.ResetTracks();
        unsafe {
            let outPtr = &mut output as *mut MidiOutputView;
            let trackPtr = output.tracks.as_mut().unwrap().as_mut_ptr();
            MidiOutputView::ProcessEvent(outPtr, trackPtr);
            let savedCursor = output.tracks.as_ref().unwrap()[0].loopCursor;
            // CC2 saves the cursor right after its data bytes (before the
            // delta of the following event is consumed).
            assert_eq!(savedCursor, 4);
            assert_eq!(output.loopTempoMicroseconds, 1000000);
            MidiOutputView::ProcessEvent(outPtr, trackPtr);
            // CC4 restores the saved cursor, then the trailing delta read
            // advances it by one byte.
            assert_eq!(output.tracks.as_ref().unwrap()[0].cursor, savedCursor + 1);
        }
    }
}
