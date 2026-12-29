// Port of ZWave.cpp (wave file / CSound / CStreamingSound / CSoundManager
// DirectSound utility layer).
//
// Platform note (web): DirectSound COM calls are replaced by the
// `crate::Sound::AudioBackend` trait; the default in-memory stub records
// buffer state/contents. Real WebAudio buffer/streaming implementation will
// live behind the same trait (TODO(WebAudio)).

use core::ffi::c_void;
use core::ptr::null_mut;

use crate::Platform::{self, HANDLE, HWND};
use crate::Sound::{
    audio_backend, g_FrontEndSoundBgmVolume, g_SoundBgmFileBaseOffset, sound_fill_silence,
    AudioBackend, SoundBufferDesc, SoundHandle, CO_E_NOTINITIALIZED, DSBCAPS_CTRLPOSITIONNOTIFY,
    DSBCAPS_CTRLVOLUME, DSBCAPS_GETCURRENTPOSITION2, DSBCAPS_GLOBALFOCUS, DSBCAPS_LOCSOFTWARE,
    DSBCAPS_PRIMARYBUFFER, DSBPLAY_LOOPING, DSBSTATUS_BUFFERLOST, DSBSTATUS_PLAYING,
    DSBVOLUME_MIN, DSERR_BUFFERLOST, E_FAIL, E_INVALIDARG, E_NOINTERFACE, E_NOTIMPL,
    E_UNEXPECTED, HRESULT, S_FALSE, S_OK, WAVE_FORMAT_PCM,
};
use crate::SoundFormat::{ThBgmFormat, WAVEFORMATEX};

// ---------------------------------------------------------------------------
// CWaveFile
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MMCKINFO {
    pub cksize: u32,
}

impl MMCKINFO {
    pub const fn new() -> Self {
        Self { cksize: 0 }
    }
}

pub struct CWaveFile {
    pub m_hmmio: u32,
    pub m_ck: MMCKINFO,
    pub m_ckRiff: MMCKINFO,
    pub m_dwSize: u32,
    pub m_mmioinfoOut: [u8; 0],
    pub m_dwFlags: u32,
    pub m_bIsReadingFromMemory: bool,
    pub m_pbData: *mut u8,
    pub m_pbDataCur: *mut u8,
    pub m_ulDataSize: u32,
    pub m_hWaveFile: HANDLE,
    pub m_pzwf: *mut ThBgmFormat,
}

impl CWaveFile {
    pub fn new() -> Self {
        Self {
            m_pzwf: null_mut(),
            m_hmmio: 0,
            m_ck: MMCKINFO::new(),
            m_ckRiff: MMCKINFO::new(),
            m_dwSize: 0,
            m_mmioinfoOut: [],
            m_dwFlags: 0,
            m_bIsReadingFromMemory: false,
            m_pbData: null_mut(),
            m_pbDataCur: null_mut(),
            m_ulDataSize: 0,
            m_hWaveFile: Platform::INVALID_HANDLE_VALUE,
        }
    }

    pub fn format_ptr(&self) -> Option<*const ThBgmFormat> {
        if self.m_pzwf.is_null() {
            None
        } else {
            Some(self.m_pzwf as *const ThBgmFormat)
        }
    }

    // Target 0x0044DBF0..0x0044DC9C. Non-read flags return success directly.
    pub fn Open(&mut self, filename: Option<&str>, format: *mut ThBgmFormat, flags: u32) -> HRESULT {
        self.m_dwFlags = flags;
        self.m_bIsReadingFromMemory = false;
        if flags == 1 {
            let filename = match filename {
                Some(name) => name,
                None => return E_INVALIDARG,
            };
            self.m_hWaveFile = Platform::CreateFileA(
                filename,
                Platform::GENERIC_READ,
                Platform::FILE_SHARE_READ,
                0,
                Platform::OPEN_EXISTING,
                Platform::FILE_ATTRIBUTE_NORMAL | Platform::FILE_FLAG_SEQUENTIAL_SCAN,
                0,
            );
            if self.m_hWaveFile == Platform::INVALID_HANDLE_VALUE {
                return E_FAIL;
            }
            self.m_pzwf = format;
            let _ = self.ResetFile(false);
            self.m_dwSize = self.m_ck.cksize;
        }
        S_OK
    }

    pub fn OpenFromMemory(
        &mut self,
        data: *mut u8,
        dataSize: u32,
        format: *mut ThBgmFormat,
        flags: u32,
    ) -> HRESULT {
        self.m_pzwf = format;
        self.m_ulDataSize = dataSize;
        self.m_pbData = data;
        self.m_pbDataCur = data;
        self.m_bIsReadingFromMemory = true;
        if flags != 0 {
            return E_NOTIMPL;
        }
        S_OK
    }

    pub fn Close(&mut self) -> HRESULT {
        if self.m_dwFlags == 1 {
            Platform::CloseHandle(self.m_hWaveFile);
            self.m_hWaveFile = Platform::INVALID_HANDLE_VALUE;
        }
        S_OK
    }

    // Target 0x0044DCA0. Rebinds a disk-backed wave object to one BGM-format row.
    pub fn Reopen(&mut self, format: *mut ThBgmFormat) -> HRESULT {
        if self.m_bIsReadingFromMemory {
            return E_FAIL;
        }
        if self.m_hWaveFile == Platform::INVALID_HANDLE_VALUE {
            return E_FAIL;
        }
        self.m_pzwf = format;
        let _ = self.ResetFile(false);
        self.m_dwSize = self.m_ck.cksize;
        S_OK
    }

    pub fn ResetFile(&mut self, looped: bool) -> HRESULT {
        if self.m_bIsReadingFromMemory {
            self.m_pbDataCur = self.m_pbData;
            if self.m_pzwf.is_null() {
                return S_OK;
            }
            unsafe {
                if (*self.m_pzwf).totalLength > 0 {
                    self.m_ulDataSize = (*self.m_pzwf).totalLength as u32;
                }
                if looped && (*self.m_pzwf).introLength > 0 {
                    self.m_pbDataCur = self.m_pbData.wrapping_add((*self.m_pzwf).introLength as usize);
                }
            }
        } else {
            if self.m_hWaveFile == 0 || self.m_hWaveFile == Platform::INVALID_HANDLE_VALUE {
                return CO_E_NOTINITIALIZED;
            }
            if self.m_pzwf.is_null() {
                return E_FAIL;
            }
            unsafe {
                let baseOffset = g_SoundBgmFileBaseOffset;
                if looped && (*self.m_pzwf).introLength > 0 {
                    Platform::SetFilePointer(
                        self.m_hWaveFile,
                        baseOffset
                            .wrapping_add((*self.m_pzwf).startOffset)
                            .wrapping_add((*self.m_pzwf).introLength),
                        0,
                        Platform::FILE_BEGIN,
                    );
                    self.m_ck.cksize =
                        ((*self.m_pzwf).totalLength - (*self.m_pzwf).introLength) as u32;
                } else {
                    Platform::SetFilePointer(
                        self.m_hWaveFile,
                        baseOffset.wrapping_add((*self.m_pzwf).startOffset),
                        0,
                        Platform::FILE_BEGIN,
                    );
                    self.m_ck.cksize = (*self.m_pzwf).totalLength as u32;
                }
            }
        }
        S_OK
    }

    // Target 0x0044DE10. Reads from the in-memory wave view or backing file.
    pub fn Read(&mut self, buffer: &mut [u8], bytesToRead: u32, bytesRead: &mut u32) -> HRESULT {
        if self.m_bIsReadingFromMemory {
            if self.m_pbDataCur.is_null() {
                return CO_E_NOTINITIALIZED;
            }
            *bytesRead = 0;
            let current = self.m_pbDataCur as usize;
            let base = self.m_pbData as usize;
            let end = base.wrapping_add(self.m_ulDataSize as usize);
            let mut toRead = bytesToRead as usize;
            if current.wrapping_add(toRead) > end {
                toRead = end.wrapping_sub(current);
            }
            let copyLength = toRead.min(buffer.len());
            if copyLength > 0 {
                unsafe {
                    core::ptr::copy_nonoverlapping(self.m_pbDataCur, buffer.as_mut_ptr(), copyLength);
                    self.m_pbDataCur = self.m_pbDataCur.add(toRead);
                }
            } else {
                unsafe {
                    self.m_pbDataCur = self.m_pbDataCur.add(toRead);
                }
            }
            *bytesRead = toRead as u32;
            return S_OK;
        }

        if self.m_hWaveFile == 0 || self.m_hWaveFile == Platform::INVALID_HANDLE_VALUE {
            return CO_E_NOTINITIALIZED;
        }
        let mut bytesIn = bytesToRead;
        if bytesIn > self.m_ck.cksize {
            bytesIn = self.m_ck.cksize;
        }
        self.m_ck.cksize = self.m_ck.cksize.wrapping_sub(bytesIn);
        let length = (bytesIn as usize).min(buffer.len());
        let size = Platform::ReadFile(self.m_hWaveFile, &mut buffer[..length]);
        *bytesRead = size;
        S_OK
    }
}

impl Drop for CWaveFile {
    fn drop(&mut self) {
        let _ = self.Close();
    }
}

// ---------------------------------------------------------------------------
// CSound (includes CStreamingSound fields/methods; Rust has no inheritance)
// ---------------------------------------------------------------------------

pub struct CSound {
    pub m_apDSBuffer: Vec<SoundHandle>,
    pub m_dwDSBufferSize: u32,
    pub m_pWaveFile: Option<Box<CWaveFile>>,
    pub m_dwNumBuffers: u32,

    pub m_iCurFadeProgress: i32,
    pub m_iTotalFade: i32,
    pub m_iFadeType: i32,
    pub m_dwPriority: u32,
    pub m_dwFlags: u32,
    pub unconsumedDword28: u32,
    pub unconsumedDword2C: u32,
    pub m_bIsPlaying: i32,
    pub m_dsbd: SoundBufferDesc,
    pub m_pSoundManager: SoundHandle,

    // CStreamingSound fields.
    pub m_dwLastPlayPos: u32,
    pub m_dwPlayProgress: u32,
    pub m_dwNextWriteOffset: u32,
    pub m_bFillNextNotificationWithSilence: i32,
    pub m_dwNotifySize: u32,
    pub m_hNotifyEvent: u32,
    pub m_bIsLocked: i32,
}

static mut g_C_RandState: u32 = 1;

fn c_rand() -> i32 {
    unsafe {
        let state = (*core::ptr::addr_of_mut!(g_C_RandState))
            .wrapping_mul(1103515245)
            .wrapping_add(12345);
        *core::ptr::addr_of_mut!(g_C_RandState) = state;
        ((state >> 16) & 0x7fff) as i32
    }
}

impl CSound {
    pub fn new(
        buffers: &[SoundHandle],
        bufferSize: u32,
        bufferCount: u32,
        waveFile: Box<CWaveFile>,
    ) -> Self {
        let mut sound = Self {
            m_apDSBuffer: Vec::new(),
            m_dwDSBufferSize: bufferSize,
            m_pWaveFile: Some(waveFile),
            m_dwNumBuffers: bufferCount,
            m_iCurFadeProgress: 0,
            m_iTotalFade: 0,
            m_iFadeType: 0,
            m_dwPriority: 0,
            m_dwFlags: 0,
            unconsumedDword28: 0,
            unconsumedDword2C: 0,
            m_bIsPlaying: 0,
            m_dsbd: SoundBufferDesc::new(),
            m_pSoundManager: 0,
            m_dwLastPlayPos: 0,
            m_dwPlayProgress: 0,
            m_dwNextWriteOffset: 0,
            m_bFillNextNotificationWithSilence: 0,
            m_dwNotifySize: 0,
            m_hNotifyEvent: 0,
            m_bIsLocked: 0,
        };
        for i in 0..bufferCount as usize {
            sound.m_apDSBuffer.push(buffers.get(i).copied().unwrap_or(0));
        }
        if let Some(&first) = sound.m_apDSBuffer.first() {
            let _ = sound.FillBufferWithSound(first, false);
            for index in 0..sound.m_apDSBuffer.len() {
                let buffer = sound.m_apDSBuffer[index];
                if buffer != 0 {
                    let _ = audio_backend().buffer_set_current_position(buffer, 0);
                }
            }
        }
        sound.m_bIsPlaying = 0;
        sound
    }

    pub fn StopFadeBuffer(&mut self) {
        if let Some(&buffer) = self.m_apDSBuffer.first() {
            if buffer != 0 {
                let _ = audio_backend().buffer_stop(buffer);
            }
        }
    }

    pub fn GetWaveFile(&mut self) -> Option<&mut CWaveFile> {
        self.m_pWaveFile.as_deref_mut()
    }

    pub fn FadeOut(&mut self, seconds: f32) {
        self.m_iFadeType = 1;
        let frames = (seconds * 60.0f32) as i32;
        self.m_iCurFadeProgress = frames;
        self.m_iTotalFade = frames;
    }

    // TH10 0x0044D110.
    pub fn FillBufferWithSound(&mut self, soundBuffer: SoundHandle, repeatIfLarger: bool) -> HRESULT {
        if soundBuffer == 0 {
            return CO_E_NOTINITIALIZED;
        }
        let hr = self.RestoreBuffer(soundBuffer, None);
        if hr < 0 {
            return hr;
        }
        let mut locked = match audio_backend().buffer_lock(soundBuffer, 0, self.m_dwDSBufferSize) {
            Ok(locked) => locked,
            Err(hr) => return hr,
        };
        let lockedSize = locked.data.len() as u32;
        let bitsPerSample = self
            .m_pWaveFile
            .as_ref()
            .and_then(|waveFile| waveFile.format_ptr())
            .map(|format| unsafe { (*format).format.wBitsPerSample })
            .unwrap_or(16);

        if let Some(waveFile) = self.m_pWaveFile.as_deref_mut() {
            let _ = waveFile.ResetFile(false);
        }
        let mut waveBytesRead: u32 = 0;
        let readHr = match self.m_pWaveFile.as_deref_mut() {
            Some(waveFile) => waveFile.Read(&mut locked.data, lockedSize, &mut waveBytesRead),
            None => CO_E_NOTINITIALIZED,
        };
        if readHr < 0 {
            let _ = audio_backend().buffer_unlock(soundBuffer, locked);
            return readHr;
        }

        if waveBytesRead == 0 {
            sound_fill_silence(&mut locked.data, bitsPerSample);
        } else if (waveBytesRead as usize) < locked.data.len() {
            if repeatIfLarger {
                let mut readSoFar = waveBytesRead as usize;
                while readSoFar < locked.data.len() {
                    let resetHr = match self.m_pWaveFile.as_deref_mut() {
                        Some(waveFile) => waveFile.ResetFile(false),
                        None => CO_E_NOTINITIALIZED,
                    };
                    if resetHr < 0 {
                        let _ = audio_backend().buffer_unlock(soundBuffer, locked);
                        return resetHr;
                    }
                    let mut bytesRead: u32 = 0;
                    let remaining = (locked.data.len() - readSoFar) as u32;
                    let readHr = match self.m_pWaveFile.as_deref_mut() {
                        Some(waveFile) => waveFile.Read(
                            &mut locked.data[readSoFar..],
                            remaining,
                            &mut bytesRead,
                        ),
                        None => CO_E_NOTINITIALIZED,
                    };
                    if readHr < 0 {
                        let _ = audio_backend().buffer_unlock(soundBuffer, locked);
                        return readHr;
                    }
                    readSoFar += bytesRead as usize;
                    if bytesRead == 0 {
                        break;
                    }
                }
            } else {
                sound_fill_silence(&mut locked.data[waveBytesRead as usize..], bitsPerSample);
            }
        }
        let _ = audio_backend().buffer_unlock(soundBuffer, locked);
        S_OK
    }

    // TH10 0x0044D300.
    pub fn RestoreBuffer(
        &mut self,
        buffer: SoundHandle,
        mut wasRestored: Option<&mut bool>,
    ) -> HRESULT {
        if buffer == 0 {
            return CO_E_NOTINITIALIZED;
        }
        if let Some(ref mut flag) = wasRestored {
            **flag = false;
        }
        let status = match audio_backend().buffer_get_status(buffer) {
            Ok(status) => status,
            Err(hr) => return hr,
        };
        if (status & DSBSTATUS_BUFFERLOST) != 0 {
            loop {
                let hr = audio_backend().buffer_restore(buffer);
                if hr == DSERR_BUFFERLOST {
                    Platform::Sleep(10);
                }
                let hr2 = audio_backend().buffer_restore(buffer);
                if hr2 == S_OK {
                    break;
                }
            }
            if let Some(ref mut flag) = wasRestored {
                **flag = true;
            }
            return S_OK;
        }
        S_FALSE
    }

    // TH10 0x0044D370.
    pub fn GetFreeBuffer(&mut self) -> SoundHandle {
        if self.m_apDSBuffer.is_empty() {
            return 0;
        }
        let count = self.m_dwNumBuffers.min(self.m_apDSBuffer.len() as u32);
        if count == 0 {
            return 0;
        }
        let mut i = 0u32;
        while i < count {
            let buffer = self.m_apDSBuffer[i as usize];
            if buffer != 0 {
                match audio_backend().buffer_get_status(buffer) {
                    Ok(status) => {
                        if (status & DSBSTATUS_PLAYING) == 0 {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
            i += 1;
        }
        if i != count {
            return self.m_apDSBuffer[i as usize];
        }
        let index = (c_rand() % count as i32) as usize;
        self.m_apDSBuffer[index.min(self.m_apDSBuffer.len() - 1)]
    }

    // Target 0x0044D3E0.
    pub fn GetBuffer(&self, index: u32) -> SoundHandle {
        if self.m_apDSBuffer.is_empty() {
            return 0;
        }
        if index >= self.m_dwNumBuffers {
            return 0;
        }
        self.m_apDSBuffer.get(index as usize).copied().unwrap_or(0)
    }

    // Target 0x0044D400. DirectSound 3D buffers are not available on web.
    pub fn Get3DBuffer(&mut self, index: u32, output: &mut *mut c_void) -> HRESULT {
        if self.m_apDSBuffer.is_empty() {
            return CO_E_NOTINITIALIZED;
        }
        if index >= self.m_dwNumBuffers {
            return E_INVALIDARG;
        }
        *output = null_mut();
        E_NOINTERFACE
    }

    // TH10 0x0044D440.
    pub fn Play(&mut self, priority: u32, flags: u32) -> HRESULT {
        if self.m_apDSBuffer.is_empty() {
            return CO_E_NOTINITIALIZED;
        }
        let buffer = self.GetFreeBuffer();
        if buffer == 0 {
            return E_FAIL;
        }
        let mut restored = false;
        let hr = self.RestoreBuffer(buffer, Some(&mut restored));
        if hr < 0 {
            return hr;
        }
        if restored {
            let hr = self.FillBufferWithSound(buffer, false);
            if hr < 0 {
                return hr;
            }
            let _ = self.Reset();
        }
        self.m_iFadeType = 0;
        self.m_iCurFadeProgress = 0;
        self.m_iTotalFade = 0;
        let _ = self.SetVolume(0);
        self.m_bIsPlaying = 1;
        self.m_dwPriority = priority;
        self.m_dwFlags = flags;
        self.unconsumedDword2C = 0;
        audio_backend().buffer_play(buffer, priority, flags)
    }

    // TH10 0x0044D4E0.
    pub fn SetVolume(&mut self, volume: i32) -> HRESULT {
        if self.m_apDSBuffer.is_empty() || self.m_apDSBuffer[0] == 0 {
            return CO_E_NOTINITIALIZED;
        }
        let mut volumeScale = unsafe { g_FrontEndSoundBgmVolume } as f32 / 100.0f32;
        if unsafe { g_FrontEndSoundBgmVolume } != 0 {
            volumeScale = 1.0f32 - volumeScale;
            volumeScale *= volumeScale;
            volumeScale = 1.0f32 - volumeScale;
            let adjusted = ((volume + 5000) as f32 * volumeScale) as i32 - 5000;
            return audio_backend().buffer_set_volume(self.m_apDSBuffer[0], adjusted);
        }
        audio_backend().buffer_set_volume(self.m_apDSBuffer[0], DSBVOLUME_MIN)
    }

    // TH10 0x0044D600.
    pub fn Reset(&mut self) -> HRESULT {
        if self.m_apDSBuffer.is_empty() {
            return CO_E_NOTINITIALIZED;
        }
        let mut hr: HRESULT = 0;
        for index in 0..self.m_apDSBuffer.len() {
            let buffer = self.m_apDSBuffer[index];
            if buffer != 0 {
                hr |= audio_backend().buffer_set_current_position(buffer, 0);
            }
        }
        hr
    }

    // TH10 0x0044D550.
    pub fn Stop(&mut self) -> HRESULT {
        if self.m_apDSBuffer.is_empty() {
            return CO_E_NOTINITIALIZED;
        }
        let mut hr: HRESULT = 0;
        self.m_bIsPlaying = 0;
        for index in 0..self.m_apDSBuffer.len() {
            let buffer = self.m_apDSBuffer[index];
            if buffer != 0 {
                hr |= audio_backend().buffer_stop(buffer);
                hr |= audio_backend().buffer_set_current_position(buffer, 0);
            }
        }
        self.m_iFadeType = 0;
        hr
    }

    // TH10 0x0044D5B0.
    pub fn Pause(&mut self) -> HRESULT {
        if self.m_apDSBuffer.is_empty() {
            return CO_E_NOTINITIALIZED;
        }
        self.m_bIsPlaying = 0;
        let first = self.m_apDSBuffer[0];
        if first == 0 {
            return E_FAIL;
        }
        audio_backend().buffer_stop(first)
    }

    // TH10 0x0044D5D0.
    pub fn Unpause(&mut self) -> HRESULT {
        if self.m_apDSBuffer.is_empty() {
            return CO_E_NOTINITIALIZED;
        }
        self.m_bIsPlaying = 1;
        let first = self.m_apDSBuffer[0];
        if first == 0 {
            return E_FAIL;
        }
        audio_backend().buffer_play(first, self.m_dwPriority, self.m_dwFlags)
    }
}

impl Drop for CSound {
    fn drop(&mut self) {
        for index in 0..self.m_apDSBuffer.len() {
            let buffer = self.m_apDSBuffer[index];
            if buffer != 0 {
                audio_backend().release_buffer(buffer);
                self.m_apDSBuffer[index] = 0;
            }
        }
        self.m_apDSBuffer.clear();
        self.m_pWaveFile = None;
    }
}

// CStreamingSound methods (folded onto CSound; trait keeps the original
// method names alongside CSound::Reset).
pub trait CStreamingSoundMethods {
    fn InitSoundBuffers(&mut self) -> HRESULT;
    fn Reset(&mut self) -> HRESULT;
    fn HandleWaveStreamNotification(&mut self, loopedPlay: bool) -> HRESULT;
}

impl CStreamingSoundMethods for CSound {
    // Target 0x0044CF20. Recreate every buffer and its sixteen notifications.
    fn InitSoundBuffers(&mut self) -> HRESULT {
        self.m_bIsPlaying = 0;
        for index in 0..self.m_apDSBuffer.len() {
            let buffer = self.m_apDSBuffer[index];
            if buffer != 0 {
                audio_backend().release_buffer(buffer);
                self.m_apDSBuffer[index] = 0;
            }
        }
        self.m_apDSBuffer.clear();
        for _bufferIndex in 0..self.m_dwNumBuffers {
            let buffer = match audio_backend().create_sound_buffer(&self.m_dsbd) {
                Ok(handle) => handle,
                Err(_) => return E_FAIL,
            };
            self.m_apDSBuffer.push(buffer);
            let mut offsets = Vec::with_capacity(16);
            for notifyIndex in 0..16u32 {
                offsets.push(
                    self.m_dwNotifySize
                        .wrapping_mul(notifyIndex.wrapping_add(1))
                        .wrapping_sub(1),
                );
            }
            let result = audio_backend().buffer_set_notification_positions(
                buffer,
                &offsets,
                self.m_hNotifyEvent,
            );
            if result < 0 {
                return E_FAIL;
            }
        }
        S_OK
    }

    // Target 0x0044DAD0.
    fn Reset(&mut self) -> HRESULT {
        if self.m_apDSBuffer.is_empty()
            || self.m_apDSBuffer[0] == 0
            || self.m_pWaveFile.is_none()
        {
            return CO_E_NOTINITIALIZED;
        }
        self.m_dwLastPlayPos = 0;
        self.m_dwPlayProgress = 0;
        self.m_dwNextWriteOffset = 0;
        self.m_bFillNextNotificationWithSilence = 0;

        let first = self.m_apDSBuffer[0];
        let mut restored = false;
        let result = self.RestoreBuffer(first, Some(&mut restored));
        if result < 0 {
            return result;
        }
        if restored {
            let result = self.FillBufferWithSound(first, false);
            if result < 0 {
                return result;
            }
        }
        if let Some(waveFile) = self.m_pWaveFile.as_deref_mut() {
            let _ = waveFile.ResetFile(false);
        }
        audio_backend().buffer_set_current_position(first, 0)
    }

    // Target 0x0044D850.
    fn HandleWaveStreamNotification(&mut self, loopedPlay: bool) -> HRESULT {
        if self.m_apDSBuffer.is_empty()
            || self.m_apDSBuffer[0] == 0
            || self.m_pWaveFile.is_none()
        {
            return CO_E_NOTINITIALIZED;
        }
        let buffer = self.m_apDSBuffer[0];
        let (_playPosition, writePosition) = audio_backend()
            .buffer_get_current_position(buffer)
            .unwrap_or((0, 0));
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = _playPosition;
            if self.m_dwNextWriteOffset >= writePosition.wrapping_sub(self.m_dwNotifySize)
                && self.m_dwNextWriteOffset < writePosition
            {
                return CO_E_NOTINITIALIZED;
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            // Web: there is no DirectSound notification event; the game loop
            // pumps this function through SoundPlayerView_ServiceBgmFades.
            // Gate refills on the real ring play cursor instead: overwrite the
            // slot at nextWriteOffset only after playback has fully passed it.
            let _ = writePosition;
            let bufferSize = self.m_dwDSBufferSize;
            let notifySize = self.m_dwNotifySize;
            if bufferSize == 0 || notifySize == 0 {
                return CO_E_NOTINITIALIZED;
            }
            let next = self.m_dwNextWriteOffset % bufferSize;
            let played = _playPosition
                .wrapping_sub(next)
                .wrapping_add(bufferSize)
                % bufferSize;
            if played < notifySize {
                return CO_E_NOTINITIALIZED;
            }
        }

        let mut restored = false;
        let hr = self.RestoreBuffer(buffer, Some(&mut restored));
        if hr < 0 {
            return hr;
        }
        if restored {
            let hr = self.FillBufferWithSound(buffer, false);
            if hr < 0 {
                return hr;
            }
            return S_OK;
        }

        let mut locked = match audio_backend().buffer_lock(
            buffer,
            self.m_dwNextWriteOffset,
            self.m_dwNotifySize,
        ) {
            Ok(locked) => locked,
            Err(hr) => return hr,
        };
        let lockedSize = locked.data.len() as u32;
        let bitsPerSample = self
            .m_pWaveFile
            .as_ref()
            .and_then(|waveFile| waveFile.format_ptr())
            .map(|format| unsafe { (*format).format.wBitsPerSample })
            .unwrap_or(16);
        let mut bytesRead: u32 = 0;
        if self.m_bFillNextNotificationWithSilence == 0 {
            let hr = match self.m_pWaveFile.as_deref_mut() {
                Some(waveFile) => waveFile.Read(&mut locked.data, lockedSize, &mut bytesRead),
                None => CO_E_NOTINITIALIZED,
            };
            if hr < 0 {
                let _ = audio_backend().buffer_unlock(buffer, locked);
                return hr;
            }
        } else {
            sound_fill_silence(&mut locked.data, bitsPerSample);
            bytesRead = lockedSize;
        }

        if bytesRead < lockedSize {
            if !loopedPlay {
                sound_fill_silence(&mut locked.data[bytesRead as usize..], bitsPerSample);
                self.m_bFillNextNotificationWithSilence = 1;
            } else {
                let mut readSoFar = bytesRead as usize;
                while readSoFar < locked.data.len() {
                    let resetHr = match self.m_pWaveFile.as_deref_mut() {
                        Some(waveFile) => waveFile.ResetFile(true),
                        None => CO_E_NOTINITIALIZED,
                    };
                    if resetHr < 0 {
                        let _ = audio_backend().buffer_unlock(buffer, locked);
                        return resetHr;
                    }
                    let remaining = (locked.data.len() - readSoFar) as u32;
                    let mut readNow: u32 = 0;
                    let readHr = match self.m_pWaveFile.as_deref_mut() {
                        Some(waveFile) => waveFile.Read(
                            &mut locked.data[readSoFar..],
                            remaining,
                            &mut readNow,
                        ),
                        None => CO_E_NOTINITIALIZED,
                    };
                    if readHr < 0 {
                        let _ = audio_backend().buffer_unlock(buffer, locked);
                        return readHr;
                    }
                    readSoFar += readNow as usize;
                    if readNow == 0 {
                        break;
                    }
                }
            }
        }

        let _ = audio_backend().buffer_unlock(buffer, locked);
        let currentPlayPosition = match audio_backend().buffer_get_current_position(buffer) {
            Ok((position, _)) => position,
            Err(hr) => return hr,
        };
        let playDelta = if currentPlayPosition < self.m_dwLastPlayPos {
            self.m_dwDSBufferSize
                .wrapping_sub(self.m_dwLastPlayPos)
                .wrapping_add(currentPlayPosition)
        } else {
            currentPlayPosition - self.m_dwLastPlayPos
        };
        self.m_dwPlayProgress = self.m_dwPlayProgress.wrapping_add(playDelta);
        self.m_dwLastPlayPos = currentPlayPosition;
        if self.m_bFillNextNotificationWithSilence != 0 {
            let waveSize = self
                .m_pWaveFile
                .as_ref()
                .map(|waveFile| waveFile.m_dwSize)
                .unwrap_or(0);
            if self.m_dwPlayProgress >= waveSize {
                let _ = audio_backend().buffer_stop(buffer);
            }
        }
        self.m_dwNextWriteOffset = self.m_dwNextWriteOffset.wrapping_add(lockedSize);
        if self.m_dwDSBufferSize != 0 {
            self.m_dwNextWriteOffset %= self.m_dwDSBufferSize;
        }
        S_OK
    }
}

// Diagnostic-only forwarding root from ZWave.cpp.
pub fn ProbePlayRoot(sound: SoundHandle, priority: u32, flags: u32) -> HRESULT {
    match crate::Sound::sound_get(sound) {
        Some(object) => object.Play(priority, flags),
        None => E_FAIL,
    }
}

// ---------------------------------------------------------------------------
// CSoundManager
// ---------------------------------------------------------------------------

pub struct CSoundManager {
    pub directSound: SoundHandle,
    // Registry handle assigned by Sound::sound_manager_alloc (replaces the
    // C++ `this` pointer stored in CSound::m_pSoundManager).
    pub handle: SoundHandle,
}

impl CSoundManager {
    pub fn new() -> Self {
        Self {
            directSound: 0,
            handle: 0,
        }
    }

    pub fn Initialize(&mut self, window: HWND, cooperativeLevel: u32) -> HRESULT {
        if self.directSound != 0 {
            audio_backend().release_device(self.directSound);
            self.directSound = 0;
        }
        let result = match audio_backend().create_device() {
            Ok(device) => device,
            Err(hr) => return hr,
        };
        self.directSound = result;
        audio_backend().set_cooperative_level(self.directSound, window, cooperativeLevel)
    }

    // Target 0x0044C7E0-0x0044C8E3.
    pub fn SetPrimaryBufferFormat(
        &mut self,
        channels: u32,
        samplesPerSecond: u32,
        bitsPerSample: u32,
    ) -> HRESULT {
        if self.directSound == 0 {
            return CO_E_NOTINITIALIZED;
        }
        let mut description = SoundBufferDesc::new();
        description.dwFlags = DSBCAPS_PRIMARYBUFFER;
        description.dwBufferBytes = 0;
        let primary = match audio_backend().create_sound_buffer(&description) {
            Ok(handle) => handle,
            Err(result) => return result,
        };
        let mut format = WAVEFORMATEX::new();
        format.wFormatTag = WAVE_FORMAT_PCM;
        format.nChannels = channels as u16;
        format.nSamplesPerSec = samplesPerSecond;
        format.wBitsPerSample = bitsPerSample as u16;
        format.nBlockAlign = ((format.wBitsPerSample / 8) * format.nChannels) as u16;
        format.nAvgBytesPerSec = format.nSamplesPerSec * format.nBlockAlign as u32;
        let result = audio_backend().buffer_set_format(primary, &format);
        // Target returns immediately on SetFormat failure without releasing primary.
        if result < 0 {
            return result;
        }
        audio_backend().release_buffer(primary);
        S_OK
    }

    pub fn CreateStreamingFromMemory(
        &mut self,
        sound: &mut SoundHandle,
        data: *mut u8,
        dataSize: u32,
        format: *mut ThBgmFormat,
        creationFlags: u32,
        algorithm: [u8; 16],
        bufferCount: u32,
        notifySize: u32,
        notifyEvent: u32,
    ) -> HRESULT {
        if self.directSound == 0 {
            return CO_E_NOTINITIALIZED;
        }
        if format.is_null() {
            return E_FAIL;
        }
        let mut waveFile = Box::new(CWaveFile::new());
        let _ = waveFile.OpenFromMemory(data, dataSize, format, 0);

        let bufferSize = notifySize.wrapping_mul(bufferCount);
        let mut description = SoundBufferDesc::new();
        description.dwFlags = creationFlags
            | DSBCAPS_CTRLPOSITIONNOTIFY
            | DSBCAPS_GLOBALFOCUS
            | DSBCAPS_GETCURRENTPOSITION2
            | DSBCAPS_CTRLVOLUME
            | DSBCAPS_LOCSOFTWARE;
        description.dwBufferBytes = bufferSize;
        description.guid3DAlgorithm = algorithm;
        description.lpwfxFormat = unsafe { (*format).format };

        let soundBuffer = match audio_backend().create_sound_buffer(&description) {
            Ok(handle) => handle,
            Err(_) => return E_FAIL,
        };
        let mut offsets = Vec::with_capacity(bufferCount as usize);
        for i in 0..bufferCount {
            offsets.push(notifySize.wrapping_mul(i).wrapping_add(notifySize).wrapping_sub(1));
        }
        let result =
            audio_backend().buffer_set_notification_positions(soundBuffer, &offsets, notifyEvent);
        if result < 0 {
            return E_FAIL;
        }
        let mut created = CSound::new(&[soundBuffer], bufferSize, 1, waveFile);
        created.m_dsbd = description;
        created.m_pSoundManager = self.handle;
        created.m_hNotifyEvent = notifyEvent;
        created.m_bIsLocked = 0;
        created.m_dwNotifySize = notifySize;
        *sound = crate::Sound::sound_alloc(created);
        S_OK
    }

    pub fn CreateStreaming(
        &mut self,
        sound: &mut SoundHandle,
        filename: &str,
        creationFlags: u32,
        algorithm: [u8; 16],
        bufferCount: u32,
        notifySize: u32,
        notifyEvent: u32,
        format: *mut ThBgmFormat,
    ) -> HRESULT {
        if self.directSound == 0 {
            return CO_E_NOTINITIALIZED;
        }
        let mut waveFile = Box::new(CWaveFile::new());
        if waveFile.Open(Some(filename), format, 1) != S_OK {
            return E_FAIL;
        }

        let bufferSize = notifySize.wrapping_mul(bufferCount);
        let mut description = SoundBufferDesc::new();
        description.dwFlags = creationFlags
            | DSBCAPS_CTRLPOSITIONNOTIFY
            | DSBCAPS_GLOBALFOCUS
            | DSBCAPS_GETCURRENTPOSITION2
            | DSBCAPS_CTRLVOLUME
            | DSBCAPS_LOCSOFTWARE;
        description.dwBufferBytes = bufferSize;
        description.guid3DAlgorithm = algorithm;
        if !format.is_null() {
            description.lpwfxFormat = unsafe { (*format).format };
        }

        let soundBuffer = match audio_backend().create_sound_buffer(&description) {
            Ok(handle) => handle,
            Err(_) => return E_FAIL,
        };
        let mut offsets = Vec::with_capacity(bufferCount as usize);
        for i in 0..bufferCount {
            offsets.push(notifySize.wrapping_mul(i).wrapping_add(notifySize).wrapping_sub(1));
        }
        let result =
            audio_backend().buffer_set_notification_positions(soundBuffer, &offsets, notifyEvent);
        if result < 0 {
            return E_FAIL;
        }
        let mut created = CSound::new(&[soundBuffer], bufferSize, 1, waveFile);
        created.m_dsbd = description;
        created.m_pSoundManager = self.handle;
        created.m_hNotifyEvent = notifyEvent;
        created.m_bIsLocked = 0;
        // CStreamingSound constructor stores the notification stride; without
        // it HandleWaveStreamNotification refuses to refill the ring.
        created.m_dwNotifySize = notifySize;
        *sound = crate::Sound::sound_alloc(created);
        S_OK
    }
}

impl Drop for CSoundManager {
    fn drop(&mut self) {
        if self.directSound != 0 {
            audio_backend().release_device(self.directSound);
            self.directSound = 0;
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;
    use crate::Sound::{
        g_FrontEndSoundBgmVolume, reset_audio_backend, sound_alloc, sound_get, sound_manager_alloc,
        sound_manager_get, sound_manager_release, stub_audio_backend,
    };

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn make_format(totalLength: i32, introLength: i32) -> ThBgmFormat {
        let mut format = ThBgmFormat::new();
        format.startOffset = 0;
        format.preloadAllocSize = 0;
        format.introLength = introLength;
        format.totalLength = totalLength;
        format.format.wFormatTag = WAVE_FORMAT_PCM;
        format.format.nChannels = 1;
        format.format.nSamplesPerSec = 22050;
        format.format.nBlockAlign = 1;
        format.format.wBitsPerSample = 8;
        format.format.nAvgBytesPerSec = 22050;
        format
    }

    #[test]
    fn wave_file_memory_read_reset_and_loop_intro() {
        let mut data = [1u8, 2, 3, 4, 5, 6];
        let mut format = make_format(6, 2);
        let mut wave = CWaveFile::new();
        assert_eq!(
            wave.OpenFromMemory(data.as_mut_ptr(), 6, &mut format, 0),
            S_OK
        );
        let mut buffer = [0u8; 4];
        let mut read = 0u32;
        assert_eq!(wave.Read(&mut buffer, 4, &mut read), S_OK);
        assert_eq!(read, 4);
        assert_eq!(&buffer, &[1, 2, 3, 4]);
        assert_eq!(wave.Read(&mut buffer, 4, &mut read), S_OK);
        assert_eq!(read, 2);
        assert_eq!(&buffer[..2], &[5, 6]);
        assert_eq!(wave.ResetFile(false), S_OK);
        assert_eq!(wave.m_ulDataSize, 6);
        assert_eq!(wave.Read(&mut buffer, 2, &mut read), S_OK);
        assert_eq!(&buffer[..2], &[1, 2]);
        assert_eq!(wave.ResetFile(true), S_OK);
        assert_eq!(wave.m_ulDataSize, 6);
        assert_eq!(wave.Read(&mut buffer, 2, &mut read), S_OK);
        assert_eq!(&buffer[..2], &[3, 4]);
        let mut flagsFormat = make_format(6, 0);
        let mut wave2 = CWaveFile::new();
        assert_eq!(
            wave2.OpenFromMemory(data.as_mut_ptr(), 6, &mut flagsFormat, 1),
            E_NOTIMPL
        );
    }

    #[test]
    fn csound_fill_buffer_repeats_or_silences() {
        let _guard = lock();
        unsafe {
            reset_audio_backend();
            let mut data = [1u8, 2, 3, 4];
            let mut format = make_format(4, 0);
            let mut wave = Box::new(CWaveFile::new());
            wave.OpenFromMemory(data.as_mut_ptr(), 4, &mut format, 0);
            let mut desc = SoundBufferDesc::new();
            desc.dwBufferBytes = 8;
            let buffer = audio_backend().create_sound_buffer(&desc).unwrap();
            let mut sound = CSound::new(&[buffer], 8, 1, wave);
            // FillBufferWithSound repeats the 4-byte stream into 8 bytes.
            assert_eq!(sound.FillBufferWithSound(buffer, true), S_OK);
            let stub = stub_audio_backend();
            assert_eq!(&stub.buffers.get(&buffer).unwrap().data[..], &[1, 2, 3, 4, 1, 2, 3, 4]);
            // Without repeat the remainder is silence (0 for 8-bit? 128 for 8-bit).
            assert_eq!(sound.FillBufferWithSound(buffer, false), S_OK);
            let stub = stub_audio_backend();
            assert_eq!(&stub.buffers.get(&buffer).unwrap().data[..], &[1, 2, 3, 4, 128, 128, 128, 128]);
        }
    }

    #[test]
    fn csound_play_stop_pause_and_volume_curve() {
        let _guard = lock();
        unsafe {
            reset_audio_backend();
            let mut data = [0u8; 4];
            let mut format = make_format(4, 0);
            let mut wave = Box::new(CWaveFile::new());
            wave.OpenFromMemory(data.as_mut_ptr(), 4, &mut format, 0);
            let mut desc = SoundBufferDesc::new();
            desc.dwBufferBytes = 4;
            let buffer = audio_backend().create_sound_buffer(&desc).unwrap();
            let mut sound = CSound::new(&[buffer], 4, 1, wave);

            let prevVolume = g_FrontEndSoundBgmVolume;
            g_FrontEndSoundBgmVolume = 0;
            assert_eq!(sound.SetVolume(-1000), S_OK);
            assert_eq!(stub_audio_backend().buffers.get(&buffer).unwrap().volume, DSBVOLUME_MIN);
            g_FrontEndSoundBgmVolume = 100;
            assert_eq!(sound.SetVolume(-1000), S_OK);
            assert_eq!(stub_audio_backend().buffers.get(&buffer).unwrap().volume, -1000);
            g_FrontEndSoundBgmVolume = prevVolume;

            assert_eq!(sound.Play(0, DSBPLAY_LOOPING), S_OK);
            assert_eq!(sound.m_bIsPlaying, 1);
            assert_eq!(sound.m_iFadeType, 0);
            assert!(stub_audio_backend().buffers.get(&buffer).unwrap().playing);
            assert_eq!(sound.Pause(), S_OK);
            assert_eq!(sound.m_bIsPlaying, 0);
            assert!(!stub_audio_backend().buffers.get(&buffer).unwrap().playing);
            assert_eq!(sound.Unpause(), S_OK);
            assert_eq!(sound.m_bIsPlaying, 1);
            assert!(stub_audio_backend().buffers.get(&buffer).unwrap().playing);
            assert_eq!(sound.Stop(), S_OK);
            assert_eq!(sound.m_bIsPlaying, 0);
            assert!(!stub_audio_backend().buffers.get(&buffer).unwrap().playing);
        }
    }

    #[test]
    fn create_streaming_from_memory_builds_sound_object() {
        let _guard = lock();
        unsafe {
            reset_audio_backend();
            let mut manager = CSoundManager::new();
            let managerHandle = sound_manager_alloc(manager);
            let manager = sound_manager_get(managerHandle).unwrap();
            assert_eq!(manager.Initialize(0, 2), S_OK);
            assert_ne!(manager.directSound, 0);

            let mut data = vec![1u8, 2, 3, 4];
            let mut format = make_format(4, 0);
            let mut sound: SoundHandle = 0;
            let result = manager.CreateStreamingFromMemory(
                &mut sound,
                data.as_mut_ptr(),
                data.len() as u32,
                &mut format,
                0,
                crate::Sound::GUID_NULL,
                16,
                2,
                123,
            );
            assert_eq!(result, S_OK);
            assert_ne!(sound, 0);
            {
                let object = sound_get(sound).unwrap();
                assert_eq!(object.m_pSoundManager, managerHandle);
                assert_eq!(object.m_hNotifyEvent, 123);
                assert_eq!(object.m_dwNumBuffers, 1);
                assert_eq!(object.m_dwDSBufferSize, 32);
            }
            // Streaming reset uses the memory wave and sets buffer position 0.
            let object = sound_get(sound).unwrap();
            assert_eq!(CStreamingSoundMethods::Reset(object), S_OK);
            let _ = crate::Sound::sound_release(sound);
            sound_manager_release(managerHandle);
        }
    }

    #[test]
    fn streaming_notification_fills_silence_at_end() {
        let _guard = lock();
        unsafe {
            reset_audio_backend();
            let mut data = [9u8, 8];
            let mut format = make_format(2, 0);
            let mut wave = Box::new(CWaveFile::new());
            wave.OpenFromMemory(data.as_mut_ptr(), 2, &mut format, 0);
            let mut desc = SoundBufferDesc::new();
            desc.dwBufferBytes = 8;
            let buffer = audio_backend().create_sound_buffer(&desc).unwrap();
            let mut sound = CSound::new(&[buffer], 8, 1, wave);
            sound.m_dwNotifySize = 4;
            sound.m_dwDSBufferSize = 8;
            sound.m_bIsPlaying = 1;
            sound.m_dwNextWriteOffset = 0;
            // Stub write position 0 -> nextWriteOffset (0) is not in
            // [0 - 4, 0), so the notification proceeds.
            assert_eq!(
                CStreamingSoundMethods::HandleWaveStreamNotification(&mut sound, false),
                S_OK
            );
            assert_eq!(sound.m_dwNextWriteOffset, 4);
            let stub = stub_audio_backend();
            let data = &stub.buffers.get(&buffer).unwrap().data;
            // Initial constructor fill consumed the 2-byte wave; the
            // notification therefore fills the next chunk with 8-bit silence
            // (128) and flags subsequent notifications as silence.
            assert_eq!(&data[..4], &[128, 128, 128, 128]);
            assert_eq!(sound.m_bFillNextNotificationWithSilence, 1);
        }
    }

    #[test]
    fn probe_play_root_forwards_to_sound() {
        let _guard = lock();
        unsafe {
            reset_audio_backend();
            let mut desc = SoundBufferDesc::new();
            desc.dwBufferBytes = 4;
            let buffer = audio_backend().create_sound_buffer(&desc).unwrap();
            let wave = Box::new(CWaveFile::new());
            let sound = sound_alloc(CSound::new(&[buffer], 4, 1, wave));
            assert_eq!(ProbePlayRoot(sound, 0, 0), S_OK);
            assert!(stub_audio_backend().buffers.get(&buffer).unwrap().playing);
            crate::Sound::sound_release(sound);
        }
    }
}
