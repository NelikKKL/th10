// Port of Sound.hpp + Sound.cpp.
//
// Platform note (web): DirectSound buffers/devices are modelled through the
// small `AudioBackend` trait below. Native builds/tests use `StubAudioBackend`
// (in-memory state machine); wasm32 builds use `WebAudioBackend`, which forwards
// buffer operations to `web/www/th10Audio.js` (`th10Audio` namespace).
// Win32 threads are single-threaded cooperative stubs: the sound data loader
// and setup thread run synchronously from SoundDataLoaderThread().

use std::collections::HashMap;

use wasm_bindgen::prelude::wasm_bindgen;

use crate::Platform::{self, DWORD, HANDLE, HWND};
use crate::SoundFormat::{ThBgmFormat, WAVEFORMATEX};
use crate::ZWave::{
    CSound, CSoundManager, CWaveFile, CStreamingSoundMethods,
};

pub type HRESULT = i32;
pub type SoundHandle = u32;

pub const S_OK: HRESULT = 0;
pub const S_FALSE: HRESULT = 1;
pub const E_FAIL: HRESULT = 0x8000_4005u32 as i32;
pub const E_INVALIDARG: HRESULT = 0x8007_0057u32 as i32;
pub const E_OUTOFMEMORY: HRESULT = 0x8007_000Eu32 as i32;
pub const E_NOTIMPL: HRESULT = 0x8000_4001u32 as i32;
pub const E_NOINTERFACE: HRESULT = 0x8000_4002u32 as i32;
pub const E_UNEXPECTED: HRESULT = 0x8000_FFFFu32 as i32;
pub const CO_E_NOTINITIALIZED: HRESULT = 0x8004_01F0u32 as i32;
pub const DSERR_BUFFERLOST: HRESULT = 0x8878_0005u32 as i32;

pub const WAVE_FORMAT_PCM: u16 = 1;
pub const DSSCL_PRIORITY: u32 = 2;

pub const DSBCAPS_PRIMARYBUFFER: u32 = 0x0000_0001;
pub const DSBCAPS_STATIC: u32 = 0x0000_0002;
pub const DSBCAPS_LOCHARDWARE: u32 = 0x0000_0004;
pub const DSBCAPS_LOCSOFTWARE: u32 = 0x0000_0008;
pub const DSBCAPS_CTRLFREQUENCY: u32 = 0x0000_0020;
pub const DSBCAPS_CTRLPAN: u32 = 0x0000_0040;
pub const DSBCAPS_CTRLVOLUME: u32 = 0x0000_0080;
pub const DSBCAPS_CTRLPOSITIONNOTIFY: u32 = 0x0000_0100;
pub const DSBCAPS_GLOBALFOCUS: u32 = 0x0000_8000;
pub const DSBCAPS_GETCURRENTPOSITION2: u32 = 0x0001_0000;

pub const DSBPLAY_LOOPING: u32 = 0x0000_0001;
pub const DSBSTATUS_PLAYING: u32 = 0x0000_0001;
pub const DSBSTATUS_BUFFERLOST: u32 = 0x0000_0002;
pub const DSBSTATUS_LOOPING: u32 = 0x0000_0004;
pub const DSBVOLUME_MIN: i32 = -10000;

pub const GUID_NULL: [u8; 16] = [0; 16];

// ---------------------------------------------------------------------------
// DirectSound-like backend abstraction (TODO(WebAudio): implement via JS)
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SoundBufferDesc {
    pub dwSize: u32,
    pub dwFlags: u32,
    pub dwBufferBytes: u32,
    pub dwReserved: u32,
    // C++ stores a pointer to WAVEFORMATEX; the Rust port keeps the value so
    // the stub does not depend on a borrowed raw pointer.
    pub lpwfxFormat: WAVEFORMATEX,
    pub guid3DAlgorithm: [u8; 16],
}

impl SoundBufferDesc {
    pub const fn new() -> Self {
        Self {
            dwSize: core::mem::size_of::<SoundBufferDesc>() as u32,
            dwFlags: 0,
            dwBufferBytes: 0,
            dwReserved: 0,
            lpwfxFormat: WAVEFORMATEX::new(),
            guid3DAlgorithm: [0; 16],
        }
    }
}

pub struct LockedBuffer {
    pub offset: u32,
    pub data: Vec<u8>,
}

pub trait AudioBackend {
    fn create_device(&mut self) -> Result<SoundHandle, HRESULT>;
    fn release_device(&mut self, device: SoundHandle);
    fn set_cooperative_level(
        &mut self,
        device: SoundHandle,
        window: HWND,
        level: u32,
    ) -> HRESULT;
    fn create_sound_buffer(&mut self, desc: &SoundBufferDesc) -> Result<SoundHandle, HRESULT>;
    fn duplicate_sound_buffer(&mut self, source: SoundHandle) -> Result<SoundHandle, HRESULT>;
    fn release_buffer(&mut self, buffer: SoundHandle);
    fn buffer_play(&mut self, buffer: SoundHandle, priority: u32, flags: u32) -> HRESULT;
    fn buffer_stop(&mut self, buffer: SoundHandle) -> HRESULT;
    fn buffer_restore(&mut self, buffer: SoundHandle) -> HRESULT;
    fn buffer_get_status(&mut self, buffer: SoundHandle) -> Result<u32, HRESULT>;
    fn buffer_set_volume(&mut self, buffer: SoundHandle, volume: i32) -> HRESULT;
    fn buffer_set_pan(&mut self, buffer: SoundHandle, pan: i32) -> HRESULT;
    fn buffer_set_current_position(&mut self, buffer: SoundHandle, position: u32) -> HRESULT;
    fn buffer_get_current_position(
        &mut self,
        buffer: SoundHandle,
    ) -> Result<(u32, u32), HRESULT>;
    fn buffer_lock(
        &mut self,
        buffer: SoundHandle,
        offset: u32,
        bytes: u32,
    ) -> Result<LockedBuffer, HRESULT>;
    fn buffer_unlock(&mut self, buffer: SoundHandle, locked: LockedBuffer) -> HRESULT;
    fn buffer_set_format(&mut self, buffer: SoundHandle, format: &WAVEFORMATEX) -> HRESULT;
    fn buffer_set_notification_positions(
        &mut self,
        buffer: SoundHandle,
        offsets: &[u32],
        event: u32,
    ) -> HRESULT;

    fn as_stub(&mut self) -> Option<&mut StubAudioBackend> {
        None
    }
}

pub struct StubSoundBuffer {
    pub desc: SoundBufferDesc,
    pub data: Vec<u8>,
    pub playing: bool,
    pub looping: bool,
    pub volume: i32,
    pub pan: i32,
    pub currentPosition: u32,
    pub writePosition: u32,
    pub priority: u32,
    pub flags: u32,
    pub isPrimary: bool,
    pub notifications: Vec<(u32, u32)>,
}

// In-memory DirectSound stand-in. It records buffer state/contents so all
// Sound.cpp / ZWave.cpp logic runs unchanged until WebAudio is wired in.
pub struct StubAudioBackend {
    nextHandle: SoundHandle,
    pub devices: HashMap<SoundHandle, bool>,
    pub buffers: HashMap<SoundHandle, StubSoundBuffer>,
    pub midiOutLog: Vec<u32>,
}

impl StubAudioBackend {
    pub fn new() -> Self {
        Self {
            nextHandle: 1,
            devices: HashMap::new(),
            buffers: HashMap::new(),
            midiOutLog: Vec::new(),
        }
    }

    fn alloc_handle(&mut self) -> SoundHandle {
        let handle = self.nextHandle;
        self.nextHandle = self.nextHandle.wrapping_add(1);
        if self.nextHandle == 0 {
            self.nextHandle = 1;
        }
        handle
    }
}

impl AudioBackend for StubAudioBackend {
    fn create_device(&mut self) -> Result<SoundHandle, HRESULT> {
        let handle = self.alloc_handle();
        self.devices.insert(handle, true);
        Ok(handle)
    }

    fn release_device(&mut self, device: SoundHandle) {
        self.devices.remove(&device);
    }

    fn set_cooperative_level(
        &mut self,
        device: SoundHandle,
        _window: HWND,
        _level: u32,
    ) -> HRESULT {
        if self.devices.contains_key(&device) {
            S_OK
        } else {
            E_FAIL
        }
    }

    fn create_sound_buffer(&mut self, desc: &SoundBufferDesc) -> Result<SoundHandle, HRESULT> {
        let handle = self.alloc_handle();
        let buffer = StubSoundBuffer {
            desc: *desc,
            data: vec![0u8; desc.dwBufferBytes as usize],
            playing: false,
            looping: false,
            volume: 0,
            pan: 0,
            currentPosition: 0,
            writePosition: 0,
            priority: 0,
            flags: 0,
            isPrimary: (desc.dwFlags & DSBCAPS_PRIMARYBUFFER) != 0,
            notifications: Vec::new(),
        };
        self.buffers.insert(handle, buffer);
        Ok(handle)
    }

    fn duplicate_sound_buffer(&mut self, source: SoundHandle) -> Result<SoundHandle, HRESULT> {
        let copy = match self.buffers.get(&source) {
            Some(buffer) => StubSoundBuffer {
                desc: buffer.desc,
                data: buffer.data.clone(),
                playing: false,
                looping: false,
                volume: buffer.volume,
                pan: buffer.pan,
                currentPosition: 0,
                writePosition: 0,
                priority: buffer.priority,
                flags: buffer.flags,
                isPrimary: buffer.isPrimary,
                notifications: Vec::new(),
            },
            None => return Err(E_FAIL),
        };
        let handle = self.alloc_handle();
        self.buffers.insert(handle, copy);
        Ok(handle)
    }

    fn release_buffer(&mut self, buffer: SoundHandle) {
        self.buffers.remove(&buffer);
    }

    fn buffer_play(&mut self, buffer: SoundHandle, priority: u32, flags: u32) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.playing = true;
                entry.looping = (flags & DSBPLAY_LOOPING) != 0;
                entry.priority = priority;
                entry.flags = flags;
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_stop(&mut self, buffer: SoundHandle) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.playing = false;
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_restore(&mut self, buffer: SoundHandle) -> HRESULT {
        if self.buffers.contains_key(&buffer) {
            S_OK
        } else {
            DSERR_BUFFERLOST
        }
    }

    fn buffer_get_status(&mut self, buffer: SoundHandle) -> Result<u32, HRESULT> {
        match self.buffers.get(&buffer) {
            Some(entry) => {
                let mut status = 0u32;
                if entry.playing {
                    status |= DSBSTATUS_PLAYING;
                    if entry.looping {
                        status |= DSBSTATUS_LOOPING;
                    }
                }
                Ok(status)
            }
            None => Err(E_FAIL),
        }
    }

    fn buffer_set_volume(&mut self, buffer: SoundHandle, volume: i32) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.volume = volume;
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_set_pan(&mut self, buffer: SoundHandle, pan: i32) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.pan = pan;
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_set_current_position(&mut self, buffer: SoundHandle, position: u32) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.currentPosition = position;
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_get_current_position(
        &mut self,
        buffer: SoundHandle,
    ) -> Result<(u32, u32), HRESULT> {
        match self.buffers.get(&buffer) {
            Some(entry) => Ok((entry.currentPosition, entry.writePosition)),
            None => Err(E_FAIL),
        }
    }

    fn buffer_lock(
        &mut self,
        buffer: SoundHandle,
        offset: u32,
        bytes: u32,
    ) -> Result<LockedBuffer, HRESULT> {
        let entry = match self.buffers.get(&buffer) {
            Some(entry) => entry,
            None => return Err(E_FAIL),
        };
        let start = offset as usize;
        let length = bytes as usize;
        let mut data = vec![0u8; length];
        if start < entry.data.len() {
            let available = (entry.data.len() - start).min(length);
            data[..available].copy_from_slice(&entry.data[start..start + available]);
        }
        Ok(LockedBuffer { offset, data })
    }

    fn buffer_unlock(&mut self, buffer: SoundHandle, locked: LockedBuffer) -> HRESULT {
        let entry = match self.buffers.get_mut(&buffer) {
            Some(entry) => entry,
            None => return E_FAIL,
        };
        let start = locked.offset as usize;
        let end = start.saturating_add(locked.data.len());
        if end > entry.data.len() {
            entry.data.resize(end, 0);
        }
        if !locked.data.is_empty() {
            entry.data[start..end].copy_from_slice(&locked.data);
        }
        S_OK
    }

    fn buffer_set_format(&mut self, buffer: SoundHandle, format: &WAVEFORMATEX) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.desc.lpwfxFormat = *format;
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_set_notification_positions(
        &mut self,
        buffer: SoundHandle,
        offsets: &[u32],
        event: u32,
    ) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.notifications = offsets.iter().map(|&offset| (offset, event)).collect();
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn as_stub(&mut self) -> Option<&mut StubAudioBackend> {
        Some(self)
    }
}

// ---------------------------------------------------------------------------
// WebAudio backend (wasm32)
// ---------------------------------------------------------------------------
//
// DirectSound's COM interfaces are mirrored at the same granularity the
// Sound.cpp / ZWave.cpp ports already use (`AudioBackend`): buffers are byte
// arrays filled through lock/unlock, playback is started/stopped by handle and
// volume/pan/position use DirectSound units (hundredths of dB). Everything
// audible happens in `web/www/th10Audio.js` behind the `th10Audio` JS object.
// Native builds never compile this module and keep `StubAudioBackend`.

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = th10Audio, js_name = createBuffer)]
    fn js_audio_create_buffer(
        handle: u32,
        flags: u32,
        bufferBytes: u32,
        formatTag: u32,
        channels: u32,
        sampleRate: u32,
        bitsPerSample: u32,
        blockAlign: u32,
    );

    #[wasm_bindgen(js_namespace = th10Audio, js_name = setBufferData)]
    fn js_audio_set_buffer_data(handle: u32, offset: u32, data: &[u8]);

    #[wasm_bindgen(js_namespace = th10Audio, js_name = duplicateBuffer)]
    fn js_audio_duplicate_buffer(dst: u32, src: u32);

    #[wasm_bindgen(js_namespace = th10Audio, js_name = releaseBuffer)]
    fn js_audio_release_buffer(handle: u32);

    #[wasm_bindgen(js_namespace = th10Audio, js_name = play)]
    fn js_audio_play(handle: u32, volume: i32, pan: i32, looping: bool);

    #[wasm_bindgen(js_namespace = th10Audio, js_name = stop)]
    fn js_audio_stop(handle: u32);

    #[wasm_bindgen(js_namespace = th10Audio, js_name = setVolume)]
    fn js_audio_set_volume(handle: u32, volume: i32);

    #[wasm_bindgen(js_namespace = th10Audio, js_name = setPan)]
    fn js_audio_set_pan(handle: u32, pan: i32);

    #[wasm_bindgen(js_namespace = th10Audio, js_name = setPosition)]
    fn js_audio_set_position(handle: u32, position: u32);

    #[wasm_bindgen(js_namespace = th10Audio, js_name = getPosition)]
    fn js_audio_get_position(handle: u32) -> u32;

    #[wasm_bindgen(js_namespace = th10Audio, js_name = resumeContext)]
    fn js_audio_resume_context();

    #[wasm_bindgen(js_namespace = th10Audio, js_name = fadeOut)]
    fn js_audio_fade_out(handle: u32, seconds: f32);
}

#[cfg(target_arch = "wasm32")]
pub struct WebAudioBufferState {
    pub desc: SoundBufferDesc,
    pub data: Vec<u8>,
    pub playing: bool,
    pub looping: bool,
    pub volume: i32,
    pub pan: i32,
    pub currentPosition: u32,
    pub isPrimary: bool,
    pub notifications: Vec<(u32, u32)>,
}

#[cfg(target_arch = "wasm32")]
pub struct WebAudioBackend {
    nextHandle: SoundHandle,
    pub devices: HashMap<SoundHandle, bool>,
    pub buffers: HashMap<SoundHandle, WebAudioBufferState>,
}

#[cfg(target_arch = "wasm32")]
impl WebAudioBackend {
    pub fn new() -> Self {
        Self {
            nextHandle: 1,
            devices: HashMap::new(),
            buffers: HashMap::new(),
        }
    }

    fn alloc_handle(&mut self) -> SoundHandle {
        let handle = self.nextHandle;
        self.nextHandle = self.nextHandle.wrapping_add(1);
        if self.nextHandle == 0 {
            self.nextHandle = 1;
        }
        handle
    }
}

#[cfg(target_arch = "wasm32")]
impl AudioBackend for WebAudioBackend {
    fn create_device(&mut self) -> Result<SoundHandle, HRESULT> {
        let handle = self.alloc_handle();
        self.devices.insert(handle, true);
        Ok(handle)
    }

    fn release_device(&mut self, device: SoundHandle) {
        self.devices.remove(&device);
    }

    fn set_cooperative_level(
        &mut self,
        device: SoundHandle,
        _window: HWND,
        _level: u32,
    ) -> HRESULT {
        if self.devices.contains_key(&device) {
            S_OK
        } else {
            E_FAIL
        }
    }

    fn create_sound_buffer(&mut self, desc: &SoundBufferDesc) -> Result<SoundHandle, HRESULT> {
        let handle = self.alloc_handle();
        let format = desc.lpwfxFormat;
        let entry = WebAudioBufferState {
            desc: *desc,
            data: vec![0u8; desc.dwBufferBytes as usize],
            playing: false,
            looping: false,
            volume: 0,
            pan: 0,
            currentPosition: 0,
            isPrimary: (desc.dwFlags & DSBCAPS_PRIMARYBUFFER) != 0,
            notifications: Vec::new(),
        };
        self.buffers.insert(handle, entry);
        js_audio_create_buffer(
            handle,
            desc.dwFlags,
            desc.dwBufferBytes,
            format.wFormatTag as u32,
            format.nChannels as u32,
            format.nSamplesPerSec,
            format.wBitsPerSample as u32,
            format.nBlockAlign as u32,
        );
        Ok(handle)
    }

    fn duplicate_sound_buffer(&mut self, source: SoundHandle) -> Result<SoundHandle, HRESULT> {
        let copy = match self.buffers.get(&source) {
            Some(buffer) => WebAudioBufferState {
                desc: buffer.desc,
                data: buffer.data.clone(),
                playing: false,
                looping: false,
                volume: buffer.volume,
                pan: buffer.pan,
                currentPosition: 0,
                isPrimary: buffer.isPrimary,
                notifications: Vec::new(),
            },
            None => return Err(E_FAIL),
        };
        let handle = self.alloc_handle();
        self.buffers.insert(handle, copy);
        js_audio_duplicate_buffer(handle, source);
        Ok(handle)
    }

    fn release_buffer(&mut self, buffer: SoundHandle) {
        if self.buffers.remove(&buffer).is_some() {
            js_audio_release_buffer(buffer);
        }
    }

    fn buffer_play(&mut self, buffer: SoundHandle, _priority: u32, flags: u32) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.playing = true;
                entry.looping = (flags & DSBPLAY_LOOPING) != 0;
                let volume = entry.volume;
                let pan = entry.pan;
                let looping = entry.looping;
                js_audio_play(buffer, volume, pan, looping);
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_stop(&mut self, buffer: SoundHandle) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.playing = false;
                js_audio_stop(buffer);
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_restore(&mut self, buffer: SoundHandle) -> HRESULT {
        if self.buffers.contains_key(&buffer) {
            S_OK
        } else {
            DSERR_BUFFERLOST
        }
    }

    fn buffer_get_status(&mut self, buffer: SoundHandle) -> Result<u32, HRESULT> {
        match self.buffers.get(&buffer) {
            Some(entry) => {
                let mut status = 0u32;
                if entry.playing {
                    status |= DSBSTATUS_PLAYING;
                    if entry.looping {
                        status |= DSBSTATUS_LOOPING;
                    }
                }
                Ok(status)
            }
            None => Err(E_FAIL),
        }
    }

    fn buffer_set_volume(&mut self, buffer: SoundHandle, volume: i32) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.volume = volume;
                js_audio_set_volume(buffer, volume);
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_set_pan(&mut self, buffer: SoundHandle, pan: i32) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.pan = pan;
                js_audio_set_pan(buffer, pan);
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_set_current_position(&mut self, buffer: SoundHandle, position: u32) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.currentPosition = position;
                js_audio_set_position(buffer, position);
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_get_current_position(
        &mut self,
        buffer: SoundHandle,
    ) -> Result<(u32, u32), HRESULT> {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                // The JS side tracks the real ring-buffer play cursor.
                let position = js_audio_get_position(buffer);
                entry.currentPosition = position;
                Ok((position, position))
            }
            None => Err(E_FAIL),
        }
    }

    fn buffer_lock(
        &mut self,
        buffer: SoundHandle,
        offset: u32,
        bytes: u32,
    ) -> Result<LockedBuffer, HRESULT> {
        let entry = match self.buffers.get(&buffer) {
            Some(entry) => entry,
            None => return Err(E_FAIL),
        };
        let start = offset as usize;
        let length = bytes as usize;
        let mut data = vec![0u8; length];
        if start < entry.data.len() {
            let available = (entry.data.len() - start).min(length);
            data[..available].copy_from_slice(&entry.data[start..start + available]);
        }
        Ok(LockedBuffer { offset, data })
    }

    fn buffer_unlock(&mut self, buffer: SoundHandle, locked: LockedBuffer) -> HRESULT {
        let entry = match self.buffers.get_mut(&buffer) {
            Some(entry) => entry,
            None => return E_FAIL,
        };
        let start = locked.offset as usize;
        let end = start.saturating_add(locked.data.len());
        if end > entry.data.len() {
            entry.data.resize(end, 0);
        }
        if !locked.data.is_empty() {
            entry.data[start..end].copy_from_slice(&locked.data);
        }
        js_audio_set_buffer_data(buffer, locked.offset, &locked.data);
        S_OK
    }

    fn buffer_set_format(&mut self, buffer: SoundHandle, format: &WAVEFORMATEX) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.desc.lpwfxFormat = *format;
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn buffer_set_notification_positions(
        &mut self,
        buffer: SoundHandle,
        offsets: &[u32],
        event: u32,
    ) -> HRESULT {
        match self.buffers.get_mut(&buffer) {
            Some(entry) => {
                entry.notifications = offsets.iter().map(|&offset| (offset, event)).collect();
                S_OK
            }
            None => E_FAIL,
        }
    }

    fn as_stub(&mut self) -> Option<&mut StubAudioBackend> {
        None
    }
}

static mut g_AudioBackend: Option<Box<dyn AudioBackend>> = None;

pub fn audio_backend() -> &'static mut dyn AudioBackend {
    unsafe {
        let slot = &mut *core::ptr::addr_of_mut!(g_AudioBackend);
        if slot.is_none() {
            #[cfg(target_arch = "wasm32")]
            {
                *slot = Some(Box::new(WebAudioBackend::new()));
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                *slot = Some(Box::new(StubAudioBackend::new()));
            }
        }
        slot.as_deref_mut().unwrap()
    }
}

pub fn stub_audio_backend() -> &'static mut StubAudioBackend {
    audio_backend()
        .as_stub()
        .expect("audio backend is not the in-memory stub")
}

pub fn reset_audio_backend() {
    unsafe {
        #[cfg(target_arch = "wasm32")]
        {
            *core::ptr::addr_of_mut!(g_AudioBackend) = Some(Box::new(WebAudioBackend::new()));
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            *core::ptr::addr_of_mut!(g_AudioBackend) = Some(Box::new(StubAudioBackend::new()));
        }
    }
}

// ---------------------------------------------------------------------------
// Sound.cpp data tables and strings
// ---------------------------------------------------------------------------

// Target pointer table 0x00474B40, in load order. Pointer slots are mutable.
pub static mut g_SoundFileNames: [&'static str; 37] = [
    "se_plst00.wav",
    "se_enep00.wav",
    "se_pldead00.wav",
    "se_power0.wav",
    "se_power1.wav",
    "se_tan00.wav",
    "se_tan01.wav",
    "se_tan02.wav",
    "se_ok00.wav",
    "se_cancel00.wav",
    "se_select00.wav",
    "se_gun00.wav",
    "se_cat00.wav",
    "se_lazer00.wav",
    "se_lazer01.wav",
    "se_enep01.wav",
    "se_damage00.wav",
    "se_item00.wav",
    "se_kira00.wav",
    "se_kira01.wav",
    "se_kira02.wav",
    "se_timeout.wav",
    "se_graze.wav",
    "se_powerup.wav",
    "se_pause.wav",
    "se_cardget.wav",
    "se_option.wav",
    "se_damage01.wav",
    "se_timeout2.wav",
    "se_invalid.wav",
    "se_slash.wav",
    "se_ch00.wav",
    "se_ch01.wav",
    "se_hint00.wav",
    "se_extend.wav",
    "se_bonus3.wav",
    "se_water.wav",
];

// Shift-JIS diagnostics decoded to UTF-8.
pub static g_SoundDataLoadErrorFormat: &str =
    "error : Sound ファイルが読み込めない データを確認 %s\r\n";
pub static g_SoundInitSuccessFormat: &str = "DirectSound は正常に初期化されました\r\n";
pub static g_SoundInitFailureFormat: &str =
    "DirectSound オブジェクトの初期化が失敗したよ\r\n";
pub static g_SoundNotRiffFormat: &str = "Wav ファイルじゃない %s\r\n";
pub static g_SoundInvalidWaveFormat: &str = "Wav ファイルじゃない? %s\r\n";

// ProductData.asm globals referenced by Sound.cpp / ZWave.cpp / FrontEnd.cpp.
// FrontEnd.rs is the single owner of the g_FrontEnd* globals; re-exported
// here so Sound.rs / ZWave.rs reference the same statics.
pub use crate::FrontEnd::{
    g_FrontEndProfileData, g_FrontEndSoundBgmVolume, g_FrontEndSupervisorFlags,
};
pub static mut g_SoundBgmFileBaseOffset: i32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SoundCueMetadata {
    pub volume: i16,
    pub unknown002: i16,
    pub unknown004: i32,
}

impl SoundCueMetadata {
    pub const fn new() -> Self {
        Self {
            volume: 0,
            unknown002: 0,
            unknown004: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SoundPlaybackMetadata {
    pub sampleIndex: i32,
    pub volume: i16,
    pub unknown006: i16,
}

impl SoundPlaybackMetadata {
    pub const fn new() -> Self {
        Self {
            sampleIndex: 0,
            volume: 0,
            unknown006: 0,
        }
    }
}

// ProductData.asm: g_SoundPlaybackMetadata at 0x004749C8 (47 entries) and
// g_SoundCueMetadata at 0x004749CC (overlaps the same table at +4 bytes).
pub static g_SoundPlaybackMetadata: [SoundPlaybackMetadata; 47] = [
    SoundPlaybackMetadata { sampleIndex: 0, volume: -1900, unknown006: 0 },
    SoundPlaybackMetadata { sampleIndex: 0, volume: -2100, unknown006: 0 },
    SoundPlaybackMetadata { sampleIndex: 1, volume: -1200, unknown006: 5 },
    SoundPlaybackMetadata { sampleIndex: 1, volume: -1500, unknown006: 5 },
    SoundPlaybackMetadata { sampleIndex: 2, volume: -1100, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 3, volume: -700, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 4, volume: -700, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 5, volume: -1900, unknown006: 50 },
    SoundPlaybackMetadata { sampleIndex: 6, volume: -2200, unknown006: 50 },
    SoundPlaybackMetadata { sampleIndex: 7, volume: -2400, unknown006: 50 },
    SoundPlaybackMetadata { sampleIndex: 8, volume: -500, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 9, volume: -400, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 10, volume: -800, unknown006: 10 },
    SoundPlaybackMetadata { sampleIndex: 11, volume: -1500, unknown006: 10 },
    SoundPlaybackMetadata { sampleIndex: 12, volume: -1000, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 5, volume: -1100, unknown006: 50 },
    SoundPlaybackMetadata { sampleIndex: 13, volume: -1300, unknown006: 50 },
    SoundPlaybackMetadata { sampleIndex: 14, volume: -1400, unknown006: 50 },
    SoundPlaybackMetadata { sampleIndex: 15, volume: -900, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 16, volume: -880, unknown006: 0 },
    SoundPlaybackMetadata { sampleIndex: 17, volume: -1500, unknown006: 0 },
    SoundPlaybackMetadata { sampleIndex: 5, volume: -300, unknown006: 20 },
    SoundPlaybackMetadata { sampleIndex: 6, volume: -1800, unknown006: 20 },
    SoundPlaybackMetadata { sampleIndex: 7, volume: -1800, unknown006: 20 },
    SoundPlaybackMetadata { sampleIndex: 18, volume: -1100, unknown006: 50 },
    SoundPlaybackMetadata { sampleIndex: 19, volume: -1300, unknown006: 50 },
    SoundPlaybackMetadata { sampleIndex: 20, volume: -1500, unknown006: 50 },
    SoundPlaybackMetadata { sampleIndex: 21, volume: -500, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 22, volume: -1100, unknown006: 20 },
    SoundPlaybackMetadata { sampleIndex: 23, volume: -800, unknown006: 90 },
    SoundPlaybackMetadata { sampleIndex: 22, volume: -1200, unknown006: 20 },
    SoundPlaybackMetadata { sampleIndex: 18, volume: -500, unknown006: 50 },
    SoundPlaybackMetadata { sampleIndex: 24, volume: -800, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 25, volume: -800, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 26, volume: -800, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 27, volume: -500, unknown006: 0 },
    SoundPlaybackMetadata { sampleIndex: 28, volume: -300, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 29, volume: 0, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 30, volume: 0, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 30, volume: -600, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 8, volume: -300, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 31, volume: -300, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 32, volume: -300, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 33, volume: -300, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 34, volume: -100, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 35, volume: 0, unknown006: 100 },
    SoundPlaybackMetadata { sampleIndex: 36, volume: -800, unknown006: 50 },
];

pub static g_SoundCueMetadata: [SoundCueMetadata; 47] = [
    SoundCueMetadata { volume: -1900, unknown002: 0, unknown004: 0 },
    SoundCueMetadata { volume: -2100, unknown002: 0, unknown004: 1 },
    SoundCueMetadata { volume: -1200, unknown002: 5, unknown004: 1 },
    SoundCueMetadata { volume: -1500, unknown002: 5, unknown004: 2 },
    SoundCueMetadata { volume: -1100, unknown002: 100, unknown004: 3 },
    SoundCueMetadata { volume: -700, unknown002: 100, unknown004: 4 },
    SoundCueMetadata { volume: -700, unknown002: 100, unknown004: 5 },
    SoundCueMetadata { volume: -1900, unknown002: 50, unknown004: 6 },
    SoundCueMetadata { volume: -2200, unknown002: 50, unknown004: 7 },
    SoundCueMetadata { volume: -2400, unknown002: 50, unknown004: 8 },
    SoundCueMetadata { volume: -500, unknown002: 100, unknown004: 9 },
    SoundCueMetadata { volume: -400, unknown002: 100, unknown004: 10 },
    SoundCueMetadata { volume: -800, unknown002: 10, unknown004: 11 },
    SoundCueMetadata { volume: -1500, unknown002: 10, unknown004: 12 },
    SoundCueMetadata { volume: -1000, unknown002: 100, unknown004: 5 },
    SoundCueMetadata { volume: -1100, unknown002: 50, unknown004: 13 },
    SoundCueMetadata { volume: -1300, unknown002: 50, unknown004: 14 },
    SoundCueMetadata { volume: -1400, unknown002: 50, unknown004: 15 },
    SoundCueMetadata { volume: -900, unknown002: 100, unknown004: 16 },
    SoundCueMetadata { volume: -880, unknown002: 0, unknown004: 17 },
    SoundCueMetadata { volume: -1500, unknown002: 0, unknown004: 5 },
    SoundCueMetadata { volume: -300, unknown002: 20, unknown004: 6 },
    SoundCueMetadata { volume: -1800, unknown002: 20, unknown004: 7 },
    SoundCueMetadata { volume: -1800, unknown002: 20, unknown004: 18 },
    SoundCueMetadata { volume: -1100, unknown002: 50, unknown004: 19 },
    SoundCueMetadata { volume: -1300, unknown002: 50, unknown004: 20 },
    SoundCueMetadata { volume: -1500, unknown002: 50, unknown004: 21 },
    SoundCueMetadata { volume: -500, unknown002: 100, unknown004: 22 },
    SoundCueMetadata { volume: -1100, unknown002: 20, unknown004: 23 },
    SoundCueMetadata { volume: -800, unknown002: 90, unknown004: 22 },
    SoundCueMetadata { volume: -1200, unknown002: 20, unknown004: 18 },
    SoundCueMetadata { volume: -500, unknown002: 50, unknown004: 24 },
    SoundCueMetadata { volume: -800, unknown002: 100, unknown004: 25 },
    SoundCueMetadata { volume: -800, unknown002: 100, unknown004: 26 },
    SoundCueMetadata { volume: -800, unknown002: 100, unknown004: 27 },
    SoundCueMetadata { volume: -500, unknown002: 0, unknown004: 28 },
    SoundCueMetadata { volume: -300, unknown002: 100, unknown004: 29 },
    SoundCueMetadata { volume: 0, unknown002: 100, unknown004: 30 },
    SoundCueMetadata { volume: 0, unknown002: 100, unknown004: 30 },
    SoundCueMetadata { volume: -600, unknown002: 100, unknown004: 8 },
    SoundCueMetadata { volume: -300, unknown002: 100, unknown004: 31 },
    SoundCueMetadata { volume: -300, unknown002: 100, unknown004: 32 },
    SoundCueMetadata { volume: -300, unknown002: 100, unknown004: 33 },
    SoundCueMetadata { volume: -300, unknown002: 100, unknown004: 34 },
    SoundCueMetadata { volume: -100, unknown002: 100, unknown004: 35 },
    SoundCueMetadata { volume: 0, unknown002: 100, unknown004: 36 },
    SoundCueMetadata { volume: -800, unknown002: 50, unknown004: 0 },
];

// Values are read from the target queue switch; the names are descriptive.
pub const SOUND_COMMAND_NONE: i32 = 0;
pub const SOUND_COMMAND_PRELOAD_BGM: i32 = 1;
pub const SOUND_COMMAND_LOAD_BGM: i32 = 2;
pub const SOUND_COMMAND_STOP_BGM: i32 = 3;
pub const SOUND_COMMAND_RELEASE_BGM: i32 = 4;
pub const SOUND_COMMAND_FADE_BGM: i32 = 5;
pub const SOUND_COMMAND_PAUSE_BGM: i32 = 6;
pub const SOUND_COMMAND_UNPAUSE_BGM: i32 = 7;
pub const SOUND_COMMAND_SET_BGM_VOLUME: i32 = 8;

// ---------------------------------------------------------------------------
// Sound.hpp structs
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SoundPlayerCommand {
    pub opcode: i32,
    pub argument: i32,
    pub step: i32,
    pub path: [u8; 256],
}

impl SoundPlayerCommand {
    pub const fn new() -> Self {
        Self {
            opcode: 0,
            argument: 0,
            step: 0,
            path: [0; 256],
        }
    }
}

// Pointer fields are stored as 32-bit handles so the layout stays exactly
// 0x52d0 bytes on both wasm32 and native targets; EnemySoundQueueView overlays
// this storage at fixed C++ offsets (cueValues 0x408, soundQueue 0x620, ...).
#[repr(C)]
pub struct SoundPlayerView {
    pub directSound: u32,
    pub unknown004: [u8; 4],
    pub soundBuffers: [u32; 128],
    pub duplicateSoundBuffers: [u32; 128],
    pub unconsumedSoundMetadata: [i32; 128],
    pub initialSoundBuffer: u32,
    pub gameWindow: u32,
    pub manager: u32,
    pub bgmThreadId: u32,
    pub bgmThreadHandle: u32,
    pub unknown61C: i32,
    pub soundQueue: [i32; 12],
    pub soundQueueRequestCounts: [i32; 12],
    pub soundQueuePanData: [[i32; 128]; 12],
    pub bgmPreloadFormats: [u32; 16],
    pub bgmPreloadAllocations: [u32; 16],
    pub bgmPreloadData: [u32; 16],
    pub bgmPreloadAllocSizes: [u32; 16],
    pub loadedBgmSlot: u32,
    pub bgmFormats: u32,
    pub commandQueue: [SoundPlayerCommand; 32],
    pub bgmFileNames: [[u8; 256]; 16],
    pub unknownNameSlot: [u8; 256],
    pub bgm: u32,
    pub bgmUpdateEvent: u32,
    pub unknown5210: [u8; 8],
    pub soundSetupThreadHandle: u32,
    pub soundDataThreadHandle: u32,
    pub soundSetupThreadId: u32,
    pub soundDataLoadState: i32,
    pub soundSetupWindow: u32,
    pub soundSetupFinished: i32,
    pub soundFileData: [u32; 37],
    pub bgmVolume: i32,
    pub sfxVolume: i32,
    pub unknown52CC: i32,
}

impl SoundPlayerView {
    pub const fn zeroed() -> Self {
        Self {
            directSound: 0,
            unknown004: [0; 4],
            soundBuffers: [0; 128],
            duplicateSoundBuffers: [0; 128],
            unconsumedSoundMetadata: [0; 128],
            initialSoundBuffer: 0,
            gameWindow: 0,
            manager: 0,
            bgmThreadId: 0,
            bgmThreadHandle: 0,
            unknown61C: 0,
            soundQueue: [0; 12],
            soundQueueRequestCounts: [0; 12],
            soundQueuePanData: [[0; 128]; 12],
            bgmPreloadFormats: [0; 16],
            bgmPreloadAllocations: [0; 16],
            bgmPreloadData: [0; 16],
            bgmPreloadAllocSizes: [0; 16],
            loadedBgmSlot: 0,
            bgmFormats: 0,
            commandQueue: [SoundPlayerCommand::new(); 32],
            bgmFileNames: [[0; 256]; 16],
            unknownNameSlot: [0; 256],
            bgm: 0,
            bgmUpdateEvent: 0,
            unknown5210: [0; 8],
            soundSetupThreadHandle: 0,
            soundDataThreadHandle: 0,
            soundSetupThreadId: 0,
            soundDataLoadState: 0,
            soundSetupWindow: 0,
            soundSetupFinished: 0,
            soundFileData: [0; 37],
            bgmVolume: 0,
            sfxVolume: 0,
            unknown52CC: 0,
        }
    }
}

// ---------------------------------------------------------------------------
// Handle registries (replace C++ raw pointers with 32-bit ids)
// ---------------------------------------------------------------------------

static mut g_SoundManagers: Option<HashMap<SoundHandle, Box<CSoundManager>>> = None;
static mut g_SoundObjects: Option<HashMap<SoundHandle, Box<CSound>>> = None;
static mut g_SoundDataAllocations: Option<HashMap<SoundHandle, Vec<u8>>> = None;
static mut g_BgmFormatTables: Option<HashMap<SoundHandle, Vec<ThBgmFormat>>> = None;
static mut g_NextSoundHandle: SoundHandle = 1;

unsafe fn next_sound_handle() -> SoundHandle {
    let handle = *core::ptr::addr_of!(g_NextSoundHandle);
    let next = handle.wrapping_add(1);
    *core::ptr::addr_of_mut!(g_NextSoundHandle) = if next == 0 { 1 } else { next };
    if handle == 0 {
        1
    } else {
        handle
    }
}

pub fn sound_manager_alloc(mut manager: CSoundManager) -> SoundHandle {
    unsafe {
        let handle = next_sound_handle();
        manager.handle = handle;
        let map = (*core::ptr::addr_of_mut!(g_SoundManagers)).get_or_insert_with(HashMap::new);
        map.insert(handle, Box::new(manager));
        handle
    }
}

pub fn sound_manager_get(handle: SoundHandle) -> Option<&'static mut CSoundManager> {
    if handle == 0 {
        return None;
    }
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_SoundManagers)).get_or_insert_with(HashMap::new);
        map.get_mut(&handle).map(|boxed| &mut **boxed)
    }
}

pub fn sound_manager_exists(handle: SoundHandle) -> bool {
    if handle == 0 {
        return false;
    }
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_SoundManagers)).get_or_insert_with(HashMap::new);
        map.contains_key(&handle)
    }
}

pub fn sound_manager_release(handle: SoundHandle) {
    if handle == 0 {
        return;
    }
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_SoundManagers)).get_or_insert_with(HashMap::new);
        map.remove(&handle);
    }
}

pub fn sound_alloc(sound: CSound) -> SoundHandle {
    unsafe {
        let handle = next_sound_handle();
        let map = (*core::ptr::addr_of_mut!(g_SoundObjects)).get_or_insert_with(HashMap::new);
        map.insert(handle, Box::new(sound));
        handle
    }
}

pub fn sound_get(handle: SoundHandle) -> Option<&'static mut CSound> {
    if handle == 0 {
        return None;
    }
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_SoundObjects)).get_or_insert_with(HashMap::new);
        map.get_mut(&handle).map(|boxed| &mut **boxed)
    }
}

pub fn sound_release(handle: SoundHandle) {
    if handle == 0 {
        return;
    }
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_SoundObjects)).get_or_insert_with(HashMap::new);
        map.remove(&handle);
    }
}

pub fn sound_data_alloc(data: Vec<u8>) -> SoundHandle {
    unsafe {
        let handle = next_sound_handle();
        let map = (*core::ptr::addr_of_mut!(g_SoundDataAllocations))
            .get_or_insert_with(HashMap::new);
        map.insert(handle, data);
        handle
    }
}

pub fn sound_data_take(handle: SoundHandle) -> Option<Vec<u8>> {
    if handle == 0 {
        return None;
    }
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_SoundDataAllocations))
            .get_or_insert_with(HashMap::new);
        map.remove(&handle)
    }
}

pub fn sound_data_ptr(handle: SoundHandle) -> *mut u8 {
    if handle == 0 {
        return core::ptr::null_mut();
    }
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_SoundDataAllocations))
            .get_or_insert_with(HashMap::new);
        match map.get_mut(&handle) {
            Some(data) => data.as_mut_ptr(),
            None => core::ptr::null_mut(),
        }
    }
}

pub fn sound_data_release(handle: SoundHandle) {
    if handle == 0 {
        return;
    }
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_SoundDataAllocations))
            .get_or_insert_with(HashMap::new);
        map.remove(&handle);
    }
}

pub fn bgm_formats_alloc(formats: Vec<ThBgmFormat>) -> SoundHandle {
    unsafe {
        let handle = next_sound_handle();
        let map = (*core::ptr::addr_of_mut!(g_BgmFormatTables))
            .get_or_insert_with(HashMap::new);
        map.insert(handle, formats);
        handle
    }
}

pub fn bgm_formats_get(handle: SoundHandle) -> Option<&'static mut Vec<ThBgmFormat>> {
    if handle == 0 {
        return None;
    }
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_BgmFormatTables))
            .get_or_insert_with(HashMap::new);
        map.get_mut(&handle)
    }
}

pub fn bgm_formats_get_ptr(handle: SoundHandle, index: usize) -> *mut ThBgmFormat {
    match bgm_formats_get(handle) {
        Some(table) => match table.get_mut(index) {
            Some(entry) => entry as *mut ThBgmFormat,
            None => core::ptr::null_mut(),
        },
        None => core::ptr::null_mut(),
    }
}

pub fn bgm_formats_release(handle: SoundHandle) {
    if handle == 0 {
        return;
    }
    unsafe {
        let map = (*core::ptr::addr_of_mut!(g_BgmFormatTables))
            .get_or_insert_with(HashMap::new);
        map.remove(&handle);
    }
}

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

pub unsafe fn sound_owner_ptr() -> *mut SoundPlayerView {
    core::ptr::addr_of_mut!(crate::Main::g_MainSoundOwner) as *mut SoundPlayerView
}

pub fn copy_cstr_to_fixed(dest: &mut [u8], src: &str) {
    if dest.is_empty() {
        return;
    }
    let bytes = src.as_bytes();
    let max = dest.len() - 1;
    let len = bytes.len().min(max);
    dest[..len].copy_from_slice(&bytes[..len]);
    dest[len] = 0;
}

pub fn fixed_cstr_eq(buf: &[u8], text: &str) -> bool {
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    &buf[..end] == text.as_bytes()
}

pub fn fixed_cstr_to_string(buf: &[u8]) -> String {
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..end]).into_owned()
}

fn log_error_format(format: &str, argument: &str) -> String {
    format.replace("%s", argument)
}

unsafe fn supervisor_configuration() -> crate::GameConfiguration::GameConfigurationView {
    (*core::ptr::addr_of!(crate::Main::g_MainSupervisorView)).configuration
}

unsafe fn supervisor_options() -> u32 {
    supervisor_configuration().options
}

unsafe fn supervisor_unknown01B() -> u8 {
    supervisor_configuration().unknown01B
}

unsafe fn supervisor_unknown01C() -> u8 {
    supervisor_configuration().unknown01C
}

pub fn sound_fill_silence(buffer: &mut [u8], bits_per_sample: u16) {
    let value = if bits_per_sample == 8 { 128u8 } else { 0u8 };
    for byte in buffer.iter_mut() {
        *byte = value;
    }
}

// ---------------------------------------------------------------------------
// RIFF chunk helpers (Sound.cpp)
// ---------------------------------------------------------------------------

pub struct SoundRiffChunkPrefixView {
    pub tag: [u8; 4],
    pub byteLength: u32,
}

pub struct SoundWaveRootAfterTagView {
    pub containerBytes: u32,
    pub waveTag: [u8; 4],
}

// Target 0x0043D250. The serialized chunk length is used literally: no RIFF
// padding adjustment or malformed-input bounds repair is present in the game.
// Rust port: `data` is the chunk area slice and the returned value is the byte
// offset of the chunk payload inside `data` (C++ returned a raw pointer).
pub fn FindWaveChunk(
    data: &[u8],
    chunkSize: &mut u32,
    mut remaining: u32,
    tag: &[u8; 4],
) -> Option<usize> {
    let mut offset: usize = 0;
    while remaining > 0 {
        if offset.checked_add(8)? > data.len() {
            return None;
        }
        let size = u32::from_le_bytes([
            data[offset + 4],
            data[offset + 5],
            data[offset + 6],
            data[offset + 7],
        ]);
        *chunkSize = size;
        if &data[offset..offset + 4] == tag {
            return Some(offset + 8);
        }
        remaining = remaining.wrapping_sub(size.wrapping_add(8));
        offset = offset.checked_add(size as usize)?.checked_add(8)?;
    }
    None
}

pub fn ParseBgmFormatTable(bytes: &[u8]) -> Vec<ThBgmFormat> {
    let stride = core::mem::size_of::<ThBgmFormat>();
    let mut formats = Vec::new();
    if stride == 0 {
        return formats;
    }
    let mut offset = 0usize;
    while offset + stride <= bytes.len() {
        let format = unsafe {
            core::ptr::read_unaligned(bytes.as_ptr().add(offset) as *const ThBgmFormat)
        };
        formats.push(format);
        offset += stride;
    }
    formats
}

// ---------------------------------------------------------------------------
// CSoundManager device configuration (Sound.cpp)
// ---------------------------------------------------------------------------

unsafe fn ConfigureSoundPlayerDevice(manager: SoundHandle, window: HWND) -> HRESULT {
    let result = match sound_manager_get(manager) {
        Some(owner) => owner.Initialize(window, DSSCL_PRIORITY),
        None => E_FAIL,
    };
    if result < 0 {
        return result;
    }
    if let Some(owner) = sound_manager_get(manager) {
        let _ = owner.SetPrimaryBufferFormat(2, 44100, 16);
    }
    S_OK
}

// ---------------------------------------------------------------------------
// SoundPlayerView methods (Sound.cpp)
// ---------------------------------------------------------------------------

impl SoundPlayerView {
    // Target 0x0043CD30-0x0043D041.
    pub unsafe fn Initialize(&mut self, window: HWND) -> i32 {
        let this = self as *mut SoundPlayerView;
        for index in 0..128usize {
            (*this).unconsumedSoundMetadata[index] = -1;
        }
        for i in 0..12usize {
            (*this).soundQueue[i] = -1;
        }
        let createdManager = CSoundManager::new();
        let manager_handle = sound_manager_alloc(createdManager);
        (*this).manager = manager_handle;
        if ConfigureSoundPlayerDevice(manager_handle, window) < 0 {
            (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
                .Log(g_SoundInitFailureFormat);
            if (*this).manager != 0 {
                sound_manager_release((*this).manager);
                (*this).manager = 0;
            }
            return -1;
        }
        (*this).directSound = sound_manager_get(manager_handle)
            .map(|owner| owner.directSound)
            .unwrap_or(0);
        (*this).bgmThreadHandle = 0;

        let mut format = WAVEFORMATEX::new();
        format.cbSize = 0;
        format.wFormatTag = WAVE_FORMAT_PCM;
        format.nChannels = 2;
        format.nSamplesPerSec = 44100;
        format.nAvgBytesPerSec = 176400;
        format.nBlockAlign = 4;
        format.wBitsPerSample = 16;

        let mut description = SoundBufferDesc::new();
        description.dwFlags = DSBCAPS_LOCSOFTWARE | DSBCAPS_GLOBALFOCUS;
        description.dwBufferBytes = 0x8000;
        description.lpwfxFormat = format;

        let initialBuffer = match audio_backend().create_sound_buffer(&description) {
            Ok(handle) => handle,
            Err(_) => return -1,
        };
        (*this).initialSoundBuffer = initialBuffer;

        let mut locked = match audio_backend().buffer_lock(initialBuffer, 0, 0x8000) {
            Ok(locked) => locked,
            Err(_) => return -1,
        };
        // Target clears the requested fixed length, not the returned firstSize.
        for byte in locked.data.iter_mut().take(0x8000) {
            *byte = 0;
        }
        let _ = audio_backend().buffer_unlock(initialBuffer, locked);
        let _ = audio_backend().buffer_play(initialBuffer, 0, DSBPLAY_LOOPING);

        (*this).bgmVolume = 100;
        (*this).sfxVolume = 100;
        Platform::SetTimer(window, 0, 250, 0);
        (*this).gameWindow = window as u32;

        let globalOwner = sound_owner_ptr();
        for i in 0..37usize {
            if (*globalOwner).soundDataLoadState == 2 {
                return -1;
            }
            if (*globalOwner).LoadSoundSample(i as i32, g_SoundFileNames[i]) != 0 {
                (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
                    .Log(&log_error_format(
                        g_SoundDataLoadErrorFormat,
                        g_SoundFileNames[i],
                    ));
                return -1;
            }
        }
        (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
            .Log(g_SoundInitSuccessFormat);
        0
    }

    // Target 0x0043D390-0x0043D63B.
    pub unsafe fn LoadSoundSample(&mut self, index: i32, path: &str) -> i32 {
        let this = self as *mut SoundPlayerView;
        if (*this).manager == 0 {
            return 0;
        }
        let slot_index = index as usize;
        if slot_index >= 128 {
            return -1;
        }
        let oldBuffer = (*this).soundBuffers[slot_index];
        if oldBuffer != 0 {
            audio_backend().release_buffer(oldBuffer);
            (*this).soundBuffers[slot_index] = 0;
        }
        if slot_index >= 37 {
            return -1;
        }
        // Wait for SoundDataLoaderThread. Single-threaded web: the loader runs
        // synchronously before setup and publishes state 1 when finished, so
        // a missing slot after that point is treated as a load failure instead
        // of spinning forever.
        let globalOwner = sound_owner_ptr();
        loop {
            if (*this).soundFileData[slot_index] != 0 {
                break;
            }
            if (*globalOwner).soundDataLoadState == 2 {
                return 0;
            }
            if (*globalOwner).soundDataLoadState == 1 {
                return -1;
            }
            // No concurrent thread exists on wasm; do not block.
            return -1;
        }
        let allocationHandle = (*this).soundFileData[slot_index];
        (*this).soundFileData[slot_index] = 0;
        let allocation = match sound_data_take(allocationHandle) {
            Some(data) => data,
            None => return -1,
        };
        if allocation.len() < 4 || &allocation[0..4] != b"RIFF" {
            (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
                .Log(&log_error_format(g_SoundNotRiffFormat, path));
            return -1;
        }
        if allocation.len() < 12 {
            (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
                .Log(&log_error_format(g_SoundInvalidWaveFormat, path));
            return -1;
        }
        let remainingRoot = u32::from_le_bytes([
            allocation[4],
            allocation[5],
            allocation[6],
            allocation[7],
        ]);
        if &allocation[8..12] != b"WAVE" {
            (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
                .Log(&log_error_format(g_SoundInvalidWaveFormat, path));
            return -1;
        }
        let mut remaining = remainingRoot.wrapping_sub(12);
        let scanRemaining = remaining;
        let chunkArea = &allocation[12..];
        let mut chunkSize: u32 = 0;
        let mut format = WAVEFORMATEX::new();
        let mut samplesPosition: Option<usize> = None;
        let mut sampleSize: u32 = 0;
        if let Some(formatPosition) = FindWaveChunk(chunkArea, &mut chunkSize, scanRemaining, b"fmt ")
        {
            if formatPosition + core::mem::size_of::<WAVEFORMATEX>() <= chunkArea.len() {
                format = core::ptr::read_unaligned(
                    chunkArea.as_ptr().add(formatPosition) as *const WAVEFORMATEX,
                );
                let mut dataChunkSize: u32 = 0;
                samplesPosition =
                    FindWaveChunk(chunkArea, &mut dataChunkSize, scanRemaining, b"data");
                sampleSize = dataChunkSize;
            }
        }
        let samples = match samplesPosition {
            Some(position) if position <= chunkArea.len() => position,
            _ => {
                (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
                    .Log(&log_error_format(g_SoundInvalidWaveFormat, path));
                return -1;
            }
        };
        let mut description = SoundBufferDesc::new();
        description.dwFlags = DSBCAPS_LOCSOFTWARE
            | DSBCAPS_GLOBALFOCUS
            | DSBCAPS_CTRLPAN
            | DSBCAPS_CTRLVOLUME;
        description.dwBufferBytes = sampleSize;
        description.lpwfxFormat = format;
        let buffer = match audio_backend().create_sound_buffer(&description) {
            Ok(handle) => handle,
            Err(_) => return -1,
        };
        (*this).soundBuffers[slot_index] = buffer;
        let mut locked = match audio_backend().buffer_lock(buffer, 0, sampleSize) {
            Ok(locked) => locked,
            Err(_) => return -1,
        };
        let available = chunkArea.len() - samples;
        let copyLength = locked
            .data
            .len()
            .min(available)
            .min(sampleSize as usize);
        if copyLength > 0 {
            locked.data[..copyLength]
                .copy_from_slice(&chunkArea[samples..samples + copyLength]);
        }
        let _ = audio_backend().buffer_unlock(buffer, locked);
        0
    }

    pub unsafe fn GetFmtIndexByName(&mut self, path: &str) -> i32 {
        let separator = path.rfind('/').or_else(|| path.rfind('\\'));
        let basename = match separator {
            Some(position) => &path[position + 1..],
            None => path,
        };
        let tableHandle = self.bgmFormats;
        if tableHandle == 0 {
            return 0;
        }
        let mut index: i32 = 0;
        let mut guard = 0usize;
        loop {
            guard += 1;
            if guard > 1_000_000 {
                break;
            }
            let entry = match bgm_formats_get(tableHandle)
                .and_then(|table| table.get(index as usize))
            {
                Some(entry) => entry,
                None => {
                    index = 0;
                    return index;
                }
            };
            if entry.name[0] == 0 {
                index = 0;
                return index;
            }
            if fixed_cstr_eq(&entry.name, basename) {
                return index;
            }
            let nextIndexBits = (index as u32).wrapping_add(1u32);
            index = nextIndexBits as i32;
        }
        index
    }

    pub unsafe fn ReopenBgm(&mut self, path: &str) -> i32 {
        let this = self as *mut SoundPlayerView;
        if (*this).bgm == 0 {
            return -1;
        }
        let index = (*this).GetFmtIndexByName(path);
        let formatPointer = bgm_formats_get_ptr((*this).bgmFormats, index.max(0) as usize);
        if formatPointer.is_null() {
            return -1;
        }
        let bgm = (*this).bgm;
        if let Some(sound) = sound_get(bgm) {
            if let Some(waveFile) = sound.GetWaveFile() {
                let _ = waveFile.Reopen(formatPointer);
            }
        }
        0
    }

    pub unsafe fn PreloadBgm(&mut self, index: i32, path: &str) -> i32 {
        let this = self as *mut SoundPlayerView;
        let slot = index as usize;
        if slot >= 16 {
            return -1;
        }
        if (*this).bgmPreloadAllocations[slot] != 0
            && fixed_cstr_eq(&(*this).bgmFileNames[slot], path)
        {
            return 0;
        }
        let globalOwner = sound_owner_ptr();
        copy_cstr_to_fixed(&mut (*globalOwner).bgmFileNames[slot], path);
        if (supervisor_options() & 0x10) == 0 || (*this).manager == 0 {
            return 0;
        }
        if (*this).bgmPreloadAllocations[slot] != 0 {
            sound_data_release((*this).bgmPreloadAllocations[slot]);
            (*this).bgmPreloadAllocations[slot] = 0;
        }
        let filename = fixed_cstr_to_string(&(*this).unknownNameSlot);
        let file = Platform::CreateFileA(
            &filename,
            Platform::GENERIC_READ,
            Platform::FILE_SHARE_READ,
            0,
            Platform::OPEN_EXISTING,
            Platform::FILE_ATTRIBUTE_NORMAL | Platform::FILE_FLAG_SEQUENTIAL_SCAN,
            0,
        );
        if file == Platform::INVALID_HANDLE_VALUE {
            return -1;
        }
        let formatIndex = (*this).GetFmtIndexByName(path);
        let formatTableHandle = (*this).bgmFormats;
        let formatPointer = bgm_formats_get_ptr(formatTableHandle, formatIndex.max(0) as usize);
        if formatPointer.is_null() {
            Platform::CloseHandle(file);
            return -1;
        }
        let startOffset = (*formatPointer).startOffset;
        let trackBytes = (*formatPointer).preloadAllocSize;
        Platform::SetFilePointer(file, startOffset, 0, Platform::FILE_BEGIN);
        let mut allocation = vec![0u8; trackBytes as usize];
        let mut bytesRead: DWORD = 0;
        if !allocation.is_empty() {
            bytesRead = Platform::ReadFile(file, &mut allocation);
        }
        Platform::CloseHandle(file);
        let _ = bytesRead;
        let allocationHandle = sound_data_alloc(allocation);
        (*this).bgmPreloadFormats[slot] = formatIndex.max(0) as u32;
        (*this).bgmPreloadAllocations[slot] = allocationHandle;
        (*this).bgmPreloadData[slot] = allocationHandle;
        (*this).bgmPreloadAllocSizes[slot] = trackBytes;
        0
    }

    pub unsafe fn LoadBgm(&mut self, index: i32) -> i32 {
        let this = self as *mut SoundPlayerView;
        if (*this).manager == 0 {
            return -1;
        }
        let configuration = supervisor_configuration();
        if configuration.unknown01B == 0 {
            return -1;
        }
        if (*this).directSound == 0 {
            return -1;
        }
        let slot = index as usize;
        if slot >= 16 {
            return -1;
        }
        if (configuration.options & 0x10) == 0 {
            let path = fixed_cstr_to_string(&(*this).bgmFileNames[slot]);
            return (*this).ReopenBgm(&path);
        }
        if (*this).bgmPreloadAllocations[slot] == 0 {
            return -1;
        }
        let formatIndex = (*this).bgmPreloadFormats[slot] as usize;
        let formatPointer = bgm_formats_get_ptr((*this).bgmFormats, formatIndex);
        if formatPointer.is_null() {
            return -1;
        }
        let blockAlign = (*formatPointer).format.nBlockAlign as u32;
        let mut notifySize =
            (*formatPointer).format.nSamplesPerSec * 4 * blockAlign / 16;
        if blockAlign != 0 {
            notifySize -= notifySize % blockAlign;
        }

        (*this).bgmUpdateEvent = Platform::CreateEventA(0, 0, 0, None) as u32;
        (*this).bgmThreadHandle = 0xF000_1000u32;
        (*this).bgmThreadId = 0;

        let dataHandle = (*this).bgmPreloadData[slot];
        let dataPointer = sound_data_ptr(dataHandle);
        let dataSize = (*this).bgmPreloadAllocSizes[slot];
        let managerHandle = (*this).manager;
        let mut createdBgm: SoundHandle = 0;
        let result = match sound_manager_get(managerHandle) {
            Some(manager) => manager.CreateStreamingFromMemory(
                &mut createdBgm,
                dataPointer,
                dataSize,
                formatPointer,
                DSBCAPS_GETCURRENTPOSITION2 | DSBCAPS_CTRLPOSITIONNOTIFY,
                GUID_NULL,
                16,
                notifySize,
                (*this).bgmUpdateEvent,
            ),
            None => E_FAIL,
        };
        if result < 0 {
            return -1;
        }
        (*this).bgm = createdBgm;
        (*this).loadedBgmSlot = index as u32;
        0
    }

    // Target 0x0043E3A0..0x0043E457.
    pub unsafe fn ProcessQueues(&mut self) -> i32 {
        let this = self as *mut SoundPlayerView;
        if (*this).manager == 0 {
            return 0;
        }

        let base = (&mut (*this).commandQueue).as_mut_ptr();
        let mut command = base;

        'process: loop {
            let mut processNext = false;
            let mut remove = false;
            let opcode = (*command).opcode;
            match opcode {
                SOUND_COMMAND_SET_BGM_VOLUME => {
                    let bgm = (*this).bgm;
                    if bgm != 0 {
                        if let Some(sound) = sound_get(bgm) {
                            let _ = sound.SetVolume((*this).bgmVolume);
                        }
                    }
                    remove = true;
                }
                SOUND_COMMAND_PRELOAD_BGM => {
                    if (supervisor_options() & 0x10) != 0 {
                        if (*command).step != 0 {
                            let nextStepBits = ((*command).step as u32).wrapping_add(1u32);
                            (*command).step = nextStepBits as i32;
                            break 'process;
                        }
                        (*this).StopBgm();
                        let path = fixed_cstr_to_string(&(*command).path);
                        (*this).PreloadBgm((*command).argument, &path);
                        processNext = true;
                        remove = true;
                    } else {
                        let path = fixed_cstr_to_string(&(*command).path);
                        (*this).PreloadBgm((*command).argument, &path);
                        processNext = true;
                        remove = true;
                    }
                }
                SOUND_COMMAND_LOAD_BGM => {
                    let configuration = supervisor_configuration();
                    if (configuration.options & 0x10) != 0 && (*command).argument >= 0 {
                        let step = (*command).step;
                        if step == 0 {
                            if (*this).LoadBgm((*command).argument) != 0 {
                                remove = true;
                            }
                        } else if step == 2 {
                            let bgm = (*this).bgm;
                            if bgm != 0 {
                                let failed = match sound_get(bgm) {
                                    Some(sound) => CStreamingSoundMethods::Reset(sound) < 0,
                                    None => false,
                                };
                                if failed {
                                    remove = true;
                                }
                            }
                        } else if step == 5 {
                            let bgm = (*this).bgm;
                            if bgm == 0 {
                                remove = true;
                            } else if let Some(sound) = sound_get(bgm) {
                                let buffer = sound.GetBuffer(0);
                                let repeat = sound
                                    .GetWaveFile()
                                    .and_then(|waveFile| waveFile.format_ptr())
                                    .map(|format| (*format).totalLength != 0)
                                    .unwrap_or(false);
                                (*command).argument = if repeat { 1 } else { 0 };
                                if sound.FillBufferWithSound(buffer, repeat) < 0 {
                                    remove = true;
                                }
                            } else {
                                remove = true;
                            }
                        } else if step == 7 {
                            let bgm = (*this).bgm;
                            if bgm != 0 {
                                if let Some(sound) = sound_get(bgm) {
                                    let _ = sound.Play(0, DSBPLAY_LOOPING);
                                }
                            }
                        } else if step >= 20 {
                            remove = true;
                        }
                        if !remove {
                            let nextStepBits = ((*command).step as u32).wrapping_add(1u32);
                            (*command).step = nextStepBits as i32;
                        }
                    } else {
                        if (*this).bgm == 0 {
                            remove = true;
                        } else {
                            let step = (*command).step;
                            if step == 0 {
                                if let Some(sound) = sound_get((*this).bgm) {
                                    let _ = sound.Stop();
                                }
                            } else if step == 1 {
                                let locked = sound_get((*this).bgm)
                                    .map(|sound| sound.m_bIsLocked)
                                    .unwrap_or(0);
                                if locked != 0 {
                                    break 'process;
                                }
                                if let Some(sound) = sound_get((*this).bgm) {
                                    let _ = CStreamingSoundMethods::InitSoundBuffers(sound);
                                }
                            } else if step == 2 {
                                let path = if (*command).argument >= 0 {
                                    let argument = (*command).argument as usize;
                                    if argument < 16 {
                                        fixed_cstr_to_string(&(*this).bgmFileNames[argument])
                                    } else {
                                        String::new()
                                    }
                                } else {
                                    fixed_cstr_to_string(&(*command).path)
                                };
                                let index = (*this).GetFmtIndexByName(&path);
                                let formatPointer = bgm_formats_get_ptr(
                                    (*this).bgmFormats,
                                    index.max(0) as usize,
                                );
                                if let Some(sound) = sound_get((*this).bgm) {
                                    if let Some(waveFile) = sound.GetWaveFile() {
                                        if !formatPointer.is_null() {
                                            let _ = waveFile.Reopen(formatPointer);
                                        }
                                    }
                                }
                            } else if step == 3 {
                                let bgm = (*this).bgm;
                                if let Some(sound) = sound_get(bgm) {
                                    let buffer = sound.GetBuffer(0);
                                    let _ = CStreamingSoundMethods::Reset(sound);
                                    let repeat = sound
                                        .GetWaveFile()
                                        .and_then(|waveFile| waveFile.format_ptr())
                                        .map(|format| (*format).totalLength != 0)
                                        .unwrap_or(false);
                                    (*command).argument = if repeat { 1 } else { 0 };
                                    if sound.FillBufferWithSound(buffer, repeat) < 0 {
                                        remove = true;
                                    }
                                } else {
                                    remove = true;
                                }
                            } else if step == 4 {
                                if let Some(sound) = sound_get((*this).bgm) {
                                    let _ = sound.Play(0, DSBPLAY_LOOPING);
                                }
                            } else if step >= 7 {
                                remove = true;
                            }
                            if !remove {
                                let nextStepBits = ((*command).step as u32).wrapping_add(1u32);
                                (*command).step = nextStepBits as i32;
                            }
                        }
                    }
                }
                SOUND_COMMAND_RELEASE_BGM => {
                    if (*this).bgm == 0 {
                        remove = true;
                    } else {
                        let step = (*command).step;
                        if step == 0 {
                            if let Some(sound) = sound_get((*this).bgm) {
                                let _ = sound.Stop();
                            }
                        } else if step == 1 {
                            if (*this).bgmThreadHandle == 0 {
                                remove = true;
                            } else {
                                Platform::PostThreadMessageA(
                                    (*this).bgmThreadId,
                                    Platform::WM_QUIT,
                                    0,
                                    0,
                                );
                            }
                        } else if step == 2 {
                            if Platform::WaitForSingleObject(
                                (*this).bgmThreadHandle as HANDLE,
                                256,
                            ) != Platform::WAIT_OBJECT_0
                            {
                                Platform::PostThreadMessageA(
                                    (*this).bgmThreadId,
                                    Platform::WM_QUIT,
                                    0,
                                    0,
                                );
                                let previousStepBits =
                                    ((*command).step as u32).wrapping_sub(1u32);
                                (*command).step = previousStepBits as i32;
                            } else {
                                (*this).bgmThreadHandle = 0;
                            }
                        } else if step == 3 {
                            // CloseHandle(bgmThreadHandle); CloseHandle(bgmUpdateEvent);
                            (*this).bgmThreadHandle = 0;
                            if (*this).bgm != 0 {
                                sound_release((*this).bgm);
                                (*this).bgm = 0;
                            }
                            (*this).bgm = 0;
                        } else if step == 10 {
                            remove = true;
                        }
                        if !remove {
                            let nextStepBits = ((*command).step as u32).wrapping_add(1u32);
                            (*command).step = nextStepBits as i32;
                        }
                    }
                }
                SOUND_COMMAND_STOP_BGM => {
                    if (*this).bgm == 0 {
                        remove = true;
                    } else {
                        if (*command).step == 0 {
                            if let Some(sound) = sound_get((*this).bgm) {
                                let _ = sound.Stop();
                            }
                        } else if (*command).step == 1 {
                            remove = true;
                        }
                        if !remove {
                            let nextStepBits = ((*command).step as u32).wrapping_add(1u32);
                            (*command).step = nextStepBits as i32;
                        }
                    }
                }
                SOUND_COMMAND_FADE_BGM => {
                    FadeCurrentBgm((*command).argument as f32);
                    remove = true;
                }
                SOUND_COMMAND_PAUSE_BGM => {
                    if supervisor_unknown01B() == 1 {
                        let locked = if (*this).bgm != 0 {
                            sound_get((*this).bgm)
                                .map(|sound| sound.m_bIsLocked)
                                .unwrap_or(0)
                        } else {
                            0
                        };
                        if locked != 0 {
                            break 'process;
                        }
                        if (*this).bgm != 0 {
                            if let Some(sound) = sound_get((*this).bgm) {
                                let _ = sound.Pause();
                            }
                        }
                    }
                    remove = true;
                }
                SOUND_COMMAND_UNPAUSE_BGM => {
                    if supervisor_unknown01B() == 1 {
                        let locked = if (*this).bgm != 0 {
                            sound_get((*this).bgm)
                                .map(|sound| sound.m_bIsLocked)
                                .unwrap_or(0)
                        } else {
                            0
                        };
                        if locked != 0 {
                            break 'process;
                        }
                        if (*this).bgm != 0 {
                            if let Some(sound) = sound_get((*this).bgm) {
                                let _ = sound.Unpause();
                            }
                        }
                    }
                    remove = true;
                }
                _ => {
                    break 'process;
                }
            }

            if remove {
                let mut i = 0;
                while i < 31 {
                    if (*command).opcode == SOUND_COMMAND_NONE {
                        break;
                    }
                    *command = *command.add(1);
                    command = command.add(1);
                    i += 1;
                }
                if processNext {
                    continue 'process;
                }
            }
            break 'process;
        }

        if supervisor_unknown01C() == 0 {
            return (*this).commandQueue[0].opcode;
        }

        for i in 0..12usize {
            let soundIndex = (*this).soundQueue[i];
            if soundIndex < 0 {
                break;
            }
            (*this).soundQueue[i] = -1;
            if (*this).soundQueueRequestCounts[i] < 0 {
                let soundSlot = soundIndex as usize;
                if soundSlot < 128 {
                    let duplicate = (*this).duplicateSoundBuffers[soundSlot];
                    if duplicate != 0 {
                        let _ = audio_backend().buffer_stop(duplicate);
                    }
                }
                (*this).soundQueueRequestCounts[i] = 0;
                continue;
            }

            let mut pan: i32 = 0;
            let count = (*this).soundQueueRequestCounts[i];
            if count > 0 {
                for j in 0..(count as usize).min(128) {
                    pan = pan.wrapping_add((*this).soundQueuePanData[i][j]);
                }
                pan /= count;
            }
            (*this).soundQueueRequestCounts[i] = 0;

            let soundSlot = soundIndex as usize;
            if soundSlot >= 128 {
                continue;
            }
            let duplicate = (*this).duplicateSoundBuffers[soundSlot];
            if duplicate == 0 {
                continue;
            }
            let _ = audio_backend().buffer_stop(duplicate);
            let _ = audio_backend().buffer_set_current_position(duplicate, 0);
            let _ = audio_backend().buffer_set_pan(duplicate, pan);

            let globalOwner = sound_owner_ptr();
            if (*globalOwner).sfxVolume != 0 {
                let remaining = 1.0f32
                    - (*globalOwner).sfxVolume as f32 * 0.01f32;
                let scale = 1.0f32 - remaining * remaining * remaining;
                let cueVolume = g_SoundCueMetadata
                    .get(soundSlot)
                    .map(|entry| entry.volume as i32)
                    .unwrap_or(0);
                let volume = ((cueVolume + 5000) as f32 * scale) as i32 - 5000;
                let _ = audio_backend().buffer_set_volume(duplicate, volume);
            } else {
                let _ = audio_backend().buffer_set_volume(duplicate, -10000);
            }
            let _ = audio_backend().buffer_play(duplicate, 0, 0);
        }
        (*this).commandQueue[0].opcode
    }

    // Target 0x0043E3A0. Web: no dedicated thread; one notification step is
    // performed by the cooperative audio tick (TODO(WebAudio)).
    pub unsafe extern "system" fn BgmPlayerThread(_parameter: *mut core::ffi::c_void) -> u32 {
        let owner = sound_owner_ptr();
        if (*owner).bgm == 0 {
            return 0;
        }
        let bgm = (*owner).bgm;
        if let Some(sound) = sound_get(bgm) {
            if sound.m_bIsPlaying != 0 {
                sound.m_bIsLocked = 1;
                let _ = CStreamingSoundMethods::HandleWaveStreamNotification(sound, true);
                sound.m_bIsLocked = 0;
            }
        }
        0
    }

    // Target 0x0043E460: only slots 0..30 are available despite 32-slot
    // storage. Original unbounded copy and silent full-queue drop are retained.
    pub unsafe fn QueueCommand(&mut self, path: &str, opcode: i32, argument: i32) {
        let this = self as *mut SoundPlayerView;
        for index in 0..31usize {
            if (*this).commandQueue[index].opcode == 0 {
                (*this).commandQueue[index].opcode = opcode;
                (*this).commandQueue[index].argument = argument;
                copy_cstr_to_fixed(&mut (*this).commandQueue[index].path, path);
                (*this).commandQueue[index].step = 0;
                return;
            }
        }
    }

    // Target 0x0043D690..0x0043D780.
    pub unsafe fn OpenDiskBgm(&mut self, path: &str) -> i32 {
        let this = self as *mut SoundPlayerView;
        copy_cstr_to_fixed(&mut (*this).unknownNameSlot, path);
        if (*this).manager == 0 {
            return -1;
        }
        if (*this).directSound == 0 {
            return -1;
        }
        (*this).StopBgm();
        let formatPointer = bgm_formats_get_ptr((*this).bgmFormats, 0);
        if formatPointer.is_null() {
            return -1;
        }
        let blockAlign = (*formatPointer).format.nBlockAlign as u32;
        let mut notifySize =
            (*formatPointer).format.nSamplesPerSec * 4 * blockAlign / 16;
        if blockAlign != 0 {
            notifySize -= notifySize % blockAlign;
        }
        (*this).bgmUpdateEvent = Platform::CreateEventA(0, 0, 0, None) as u32;
        (*this).bgmThreadHandle = 0xF000_1000u32;
        (*this).bgmThreadId = 0;
        let managerHandle = (*this).manager;
        let mut createdBgm: SoundHandle = 0;
        let result = match sound_manager_get(managerHandle) {
            Some(manager) => manager.CreateStreaming(
                &mut createdBgm,
                path,
                0x10100,
                GUID_NULL,
                16,
                notifySize,
                (*this).bgmUpdateEvent,
                formatPointer,
            ),
            None => E_FAIL,
        };
        if result < 0 {
            return -1;
        }
        (*this).bgm = createdBgm;
        0
    }

    // Target 43DB60..43DC86: queue reset, loader join, then 47 duplicate
    // buffers. The attenuation reads bgmVolume even though its zero gate reads
    // sfxVolume.
    pub unsafe fn PreparePlayback(&mut self) -> i32 {
        let this = self as *mut SoundPlayerView;
        for i in 0..12usize {
            (*this).soundQueue[i] = -1;
        }
        MainJoinSoundThread(core::ptr::addr_of_mut!(crate::Main::g_MainSoundOwner) as *mut u8);
        if (*this).manager == 0 {
            return -1;
        }
        if (*this).directSound != 0 {
            for i in 0..47usize {
                let sampleIndex = g_SoundPlaybackMetadata[i].sampleIndex;
                let source = if sampleIndex >= 0 && (sampleIndex as usize) < 128 {
                    (*this).soundBuffers[sampleIndex as usize]
                } else {
                    0
                };
                let duplicate = match audio_backend().duplicate_sound_buffer(source) {
                    Ok(handle) => handle,
                    Err(_) => 0,
                };
                (*this).duplicateSoundBuffers[i] = duplicate;
                if duplicate != 0 {
                    let _ = audio_backend().buffer_set_current_position(duplicate, 0);
                    let _ = audio_backend()
                        .buffer_set_volume(duplicate, g_SoundPlaybackMetadata[i].volume as i32);
                }
            }
            let configuration = supervisor_configuration();
            (*this).bgmVolume = configuration.bgmVolume as i32;
            (*this).sfxVolume = configuration.sfxVolume as i32;
            // Publish the startup volumes for ZWave/CSound::SetVolume (the
            // options screen would otherwise be the first writer).
            crate::FrontEnd::g_FrontEndSoundBgmVolume = (*this).bgmVolume;
            crate::FrontEnd::g_FrontEndSoundSfxVolume = (*this).sfxVolume;
            if (*this).sfxVolume != 0 {
                let mut scale = 1.0f32 - (*this).bgmVolume as f32 / 100.0f32;
                scale *= scale;
                (*this).unknown52CC =
                    -5000 - ((1.0f32 - scale * scale) * -5000.0f32) as i32;
            } else {
                (*this).unknown52CC = -10000;
            }
        }
        0
    }

    // Target 421E00..421EE0. The four tests are independent and reload the
    // current sound after external calls; completed types clear without a
    // final volume set.
    pub unsafe fn ServiceBgmFades(&mut self) {
        let this = self as *mut SoundPlayerView;
        let mut sound = (*this).bgm;
        if sound == 0 {
            return;
        }
        let mut csound = match sound_get(sound) {
            Some(value) => value,
            None => return,
        };
        if csound.m_iFadeType == 1 {
            csound.m_iCurFadeProgress -= 1;
            if csound.m_iCurFadeProgress <= 0 {
                csound.m_iFadeType = 0;
                csound.StopFadeBuffer();
            } else {
                let volume = csound.m_iCurFadeProgress * 5000 / csound.m_iTotalFade - 5000;
                let _ = csound.SetVolume(volume);
            }
        }
        sound = (*this).bgm;
        csound = match sound_get(sound) {
            Some(value) => value,
            None => return,
        };
        if csound.m_iFadeType == 2 {
            csound.m_iCurFadeProgress -= 1;
            if csound.m_iCurFadeProgress <= 0 {
                csound.m_iFadeType = 0;
            } else {
                let volume = csound.m_iCurFadeProgress * -5000 / csound.m_iTotalFade;
                let _ = csound.SetVolume(volume);
            }
        }
        sound = (*this).bgm;
        csound = match sound_get(sound) {
            Some(value) => value,
            None => return,
        };
        if csound.m_iFadeType == 4 {
            csound.m_iCurFadeProgress -= 1;
            if csound.m_iCurFadeProgress <= 0 {
                csound.m_iFadeType = 0;
            } else {
                let volume = csound.m_iCurFadeProgress * 1000 / csound.m_iTotalFade - 1000;
                let _ = csound.SetVolume(volume);
            }
        }
        sound = (*this).bgm;
        csound = match sound_get(sound) {
            Some(value) => value,
            None => return,
        };
        if csound.m_iFadeType == 3 {
            csound.m_iCurFadeProgress -= 1;
            if csound.m_iCurFadeProgress <= 0 {
                csound.m_iFadeType = 0;
            } else {
                let volume = csound.m_iCurFadeProgress * -1000 / csound.m_iTotalFade;
                let _ = csound.SetVolume(volume);
            }
        }
    }

    pub unsafe fn StopBgm(&mut self) {
        let this = self as *mut SoundPlayerView;
        if (*this).bgm == 0 {
            return;
        }
        if let Some(sound) = sound_get((*this).bgm) {
            let _ = sound.Stop();
        }
        if (*this).bgmThreadHandle != 0 {
            Platform::PostThreadMessageA((*this).bgmThreadId, Platform::WM_QUIT, 0, 0);
            // Single-threaded web: WaitForSingleObject completes immediately;
            // no retry loop is needed (TODO(web threads)).
            Platform::WaitForSingleObject((*this).bgmThreadHandle as HANDLE, 256);
            (*this).bgmThreadHandle = 0;
        }
        if (*this).bgm != 0 {
            sound_release((*this).bgm);
            (*this).bgm = 0;
        }
    }

    // Helper not present in C++: parse raw thbgm.fmt bytes into the table
    // handle stored in bgmFormats (used by StartupConfigureSound).
    pub unsafe fn SetBgmFormatsFromBytes(&mut self, bytes: &[u8]) -> bool {
        let this = self as *mut SoundPlayerView;
        if (*this).bgmFormats != 0 {
            bgm_formats_release((*this).bgmFormats);
            (*this).bgmFormats = 0;
        }
        let formats = ParseBgmFormatTable(bytes);
        let handle = bgm_formats_alloc(formats);
        (*this).bgmFormats = handle;
        handle != 0
    }
}

// ---------------------------------------------------------------------------
// Free functions (Sound.cpp)
// ---------------------------------------------------------------------------

static mut g_SoundSetupThreadFakeHandle: u32 = 0xF000_2000;

// Target 0x0043D080-0x0043D0EA. Web adaptation: the loader runs synchronously
// from GameStartupRuntime and then drives SoundSetupThread once all files are
// read (state 1 marks "loader finished").
pub unsafe fn SoundDataLoaderThread() {
    let owner = sound_owner_ptr();
    let slots = (&mut (*owner).soundFileData).as_mut_ptr();
    for i in 0..37usize {
        if (*owner).soundDataLoadState == 2 {
            return;
        }
        match crate::FileSystem::OpenFile(g_SoundFileNames[i], None, 0) {
            Some(data) => {
                let handle = sound_data_alloc(data);
                *slots.add(i) = handle;
            }
            None => {
                (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
                    .Log(&log_error_format(
                        g_SoundDataLoadErrorFormat,
                        g_SoundFileNames[i],
                    ));
                (*owner).soundDataLoadState = 1;
                return;
            }
        }
    }
    if (*owner).soundDataLoadState == 0 {
        (*owner).soundDataLoadState = 1;
    }
    // Single-threaded web: run the setup thread body after loading.
    if (*owner).soundSetupThreadHandle != 0 && (*owner).soundSetupFinished == 0 {
        SoundSetupThread();
    }
}

// Target 0x0043CCF0-0x0043CD28. Publishes completion even when Initialize fails.
pub unsafe fn SoundSetupThread() {
    let owner = sound_owner_ptr();
    let window = (*owner).soundSetupWindow as HWND;
    (*owner).Initialize(window);
    // Original waits for soundDataLoadState != 0; the synchronous loader has
    // already published state 1 (or cancellation state 2).
    (*owner).soundSetupFinished = 1;
}

// Existing WinMain seam. Its caller already clears the entire owner.
pub unsafe fn MainStartSoundThread(soundOwner: *mut u8, window: HWND) {
    let owner = soundOwner as *mut SoundPlayerView;
    (*owner).soundSetupWindow = window as u32;
    // CreateThread(SoundSetupThread) is deferred to the synchronous loader on
    // the single-threaded web target; publish a non-zero handle so
    // MainJoinSoundThread follows the normal join path.
    let fake = *core::ptr::addr_of!(g_SoundSetupThreadFakeHandle);
    *core::ptr::addr_of_mut!(g_SoundSetupThreadFakeHandle) = fake.wrapping_add(1);
    if *core::ptr::addr_of!(g_SoundSetupThreadFakeHandle) == 0 {
        *core::ptr::addr_of_mut!(g_SoundSetupThreadFakeHandle) = 0xF000_2000;
    }
    (*owner).soundSetupThreadHandle = fake;
    (*owner).soundSetupThreadId = 1;
}

// Main shutdown stores cancellation state 2.
pub unsafe fn MainRequestSoundThreadStop(soundOwner: *mut u8) {
    let owner = soundOwner as *mut SoundPlayerView;
    (*owner).soundDataLoadState = 2;
}

// Target 0x0043CC40-0x0043CCEE.
pub unsafe fn MainJoinSoundThread(soundOwner: *mut u8) -> i32 {
    let owner = soundOwner as *mut SoundPlayerView;
    if (*owner).soundSetupThreadHandle != 0 {
        if (*owner).soundDataLoadState == 0 {
            (*owner).soundDataLoadState = 1;
        }
        // WaitForSingleObject returns WAIT_OBJECT_0 on web (no threads).
        (*owner).soundSetupThreadHandle = 0;
        (*owner).soundDataThreadHandle = 0;
    }
    0
}

pub unsafe fn StartSoundLoadThread() -> HANDLE {
    // CreateThread(SoundDataLoaderThread) is driven synchronously by
    // GameInitializeRuntimeSystems on web.
    let handle = Platform::CreateEventA(0, 0, 0, None);
    crate::GameStartupRuntime::g_SoundDataLoadThreadHandle = handle;
    handle
}

// Target 0x0043D120-0x0043D24C.
pub unsafe fn MainReleaseSound(soundOwner: *mut u8) -> i32 {
    let owner = soundOwner as *mut SoundPlayerView;
    if (*owner).bgmFormats != 0 {
        bgm_formats_release((*owner).bgmFormats);
        (*owner).bgmFormats = 0;
    }
    for i in 0..128usize {
        if (*owner).duplicateSoundBuffers[i] != 0 {
            audio_backend().release_buffer((*owner).duplicateSoundBuffers[i]);
            (*owner).duplicateSoundBuffers[i] = 0;
        }
        if (*owner).soundBuffers[i] != 0 {
            audio_backend().release_buffer((*owner).soundBuffers[i]);
            (*owner).soundBuffers[i] = 0;
        }
    }
    for i in 0..37usize {
        if (*owner).soundFileData[i] != 0 {
            sound_data_release((*owner).soundFileData[i]);
            (*owner).soundFileData[i] = 0;
        }
    }
    if (*owner).manager != 0 {
        Platform::KillTimer((*owner).gameWindow as HWND, 1);
        (*owner).StopBgm();
        (*owner).directSound = 0;
        if (*owner).initialSoundBuffer != 0 {
            let initial = (*owner).initialSoundBuffer;
            let _ = audio_backend().buffer_stop(initial);
            audio_backend().release_buffer(initial);
            (*owner).initialSoundBuffer = 0;
        }
        if (*owner).bgm != 0 {
            sound_release((*owner).bgm);
            (*owner).bgm = 0;
        }
        if (*owner).manager != 0 {
            sound_manager_release((*owner).manager);
            (*owner).manager = 0;
        }
        for i in 0..16usize {
            if (*owner).bgmPreloadAllocations[i] != 0 {
                sound_data_release((*owner).bgmPreloadAllocations[i]);
                (*owner).bgmPreloadAllocations[i] = 0;
                (*owner).bgmPreloadData[i] = 0;
            }
        }
    }
    0
}

unsafe fn FadeCurrentBgm(seconds: f32) {
    let owner = sound_owner_ptr();
    let soundHandle = (*owner).bgm;
    if soundHandle != 0 {
        if let Some(sound) = sound_get(soundHandle) {
            sound.FadeOut(seconds);
        }
    }
}

// Global target owner is 0x00492590; its storage remains extern-only.
pub unsafe fn FrontEndQueueSoundCommand(path: &str, opcode: i32, argument: i32) {
    let owner = sound_owner_ptr();
    (*owner).QueueCommand(path, opcode, argument);
}

pub unsafe fn SoundPlayerView_ServiceBgmFades() {
    let owner = sound_owner_ptr();
    (*owner).ServiceBgmFades();
    #[cfg(target_arch = "wasm32")]
    {
        // Web: the Win32 BGM notification thread does not exist. Pump one
        // streaming step per frame; WebAudioBackend/ZWave gate the refill on
        // the real ring-buffer play cursor, so extra calls are harmless.
        let _ = SoundPlayerView::BgmPlayerThread(core::ptr::null_mut());
    }
}

pub unsafe fn SoundPlayerView_ProcessQueues() -> i32 {
    let owner = sound_owner_ptr();
    (*owner).ProcessQueues()
}

// FrontEnd.cpp: FrontEndLoadMusic / FrontEndPlayMusic (owner: FrontEnd.rs).
pub use crate::FrontEnd::{FrontEndLoadMusic, FrontEndPlayMusic};

// ProductBridge.cpp: GameStartSoundState / GameStopSoundState (owner: ProductBridge.rs).
pub use crate::ProductBridge::{GameStartSoundState, GameStopSoundState};

// Startup.cpp sound block (StartupThread): opens ../../bgm/thbgm.fmt, calls
// PreparePlayback() and opens thbgm.dat (or remembers it for preload mode).
pub unsafe fn StartupConfigureSound() {
    let owner = sound_owner_ptr();
    match crate::FileSystem::OpenFile("../../bgm/thbgm.fmt", None, 0) {
        Some(data) => {
            (*owner).SetBgmFormatsFromBytes(&data);
        }
        None => {
            (*owner).bgmFormats = 0;
            (*core::ptr::addr_of_mut!(crate::GameErrorContext::g_GameErrorContext))
                .Log(crate::Startup::g_StartupBgmError);
        }
    }
    (*owner).PreparePlayback();
    if crate::FileSystem::CheckIfFileAlreadyExists("thbgm.dat") != 0 {
        if (supervisor_options() & 0x10) == 0 {
            (*owner).OpenDiskBgm("thbgm.dat");
        } else {
            copy_cstr_to_fixed(&mut (*owner).unknownNameSlot, "thbgm.dat");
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

    fn lock() -> std::sync::MutexGuard<'static, ()> {
        g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn wav_bytes(samples: &[u8]) -> Vec<u8> {
        let mut format = WAVEFORMATEX::new();
        format.wFormatTag = WAVE_FORMAT_PCM;
        format.nChannels = 1;
        format.nSamplesPerSec = 22050;
        format.nAvgBytesPerSec = 22050;
        format.nBlockAlign = 1;
        format.wBitsPerSample = 8;
        format.cbSize = 0;
        let fmt_bytes = unsafe {
            core::slice::from_raw_parts(
                &format as *const WAVEFORMATEX as *const u8,
                core::mem::size_of::<WAVEFORMATEX>(),
            )
        };
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        let riff_size = 4 + 8 + fmt_bytes.len() as u32 + 8 + samples.len() as u32;
        out.extend_from_slice(&riff_size.to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&(fmt_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(fmt_bytes);
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(samples.len() as u32).to_le_bytes());
        out.extend_from_slice(samples);
        out
    }

    #[test]
    fn sound_player_view_layout() {
        assert_eq!(core::mem::size_of::<SoundPlayerView>(), 0x52d0);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, duplicateSoundBuffers), 0x208);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, manager), 0x610);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, soundQueue), 0x620);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, soundQueueRequestCounts), 0x650);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, soundQueuePanData), 0x680);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, bgmPreloadFormats), 0x1e80);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, bgmFormats), 0x1f84);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, commandQueue), 0x1f88);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, bgmFileNames), 0x4108);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, unknownNameSlot), 0x5108);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, bgm), 0x5208);
        assert_eq!(core::mem::offset_of!(SoundPlayerView, bgmVolume), 0x52c4);
        assert_eq!(core::mem::size_of::<SoundPlayerCommand>(), 0x10c);
        assert_eq!(core::mem::size_of::<SoundCueMetadata>(), 8);
        assert_eq!(core::mem::size_of::<SoundPlaybackMetadata>(), 8);
        assert_eq!(g_SoundPlaybackMetadata.len(), 47);
        assert_eq!(g_SoundCueMetadata.len(), 47);
    }

    #[test]
    fn sound_queue_overlay_matches_enemy_view() {
        #[repr(align(8))]
        struct AlignedStorage([u8; 0x52d0]);
        let mut storage = AlignedStorage([0u8; 0x52d0]);
        unsafe {
            let player = storage.0.as_mut_ptr() as *mut SoundPlayerView;
            let enemy = storage.0.as_mut_ptr() as *mut crate::EnemySoundQueue::EnemySoundQueueView;
            (*player).soundQueue[0] = 7;
            assert_eq!((*enemy).activeSoundIds[0], 7);
            (*enemy).sampleCounts[0] = 3;
            assert_eq!((*player).soundQueueRequestCounts[0], 3);
            (*enemy).samples[0][1] = 42;
            assert_eq!((*player).soundQueuePanData[0][1], 42);
        }
    }

    #[test]
    fn find_wave_chunk_locates_fmt_and_data() {
        let mut format = WAVEFORMATEX::new();
        format.wFormatTag = WAVE_FORMAT_PCM;
        format.nChannels = 2;
        format.nSamplesPerSec = 44100;
        format.wBitsPerSample = 16;
        let mut chunk_area = Vec::new();
        chunk_area.extend_from_slice(b"JUNK");
        chunk_area.extend_from_slice(&4u32.to_le_bytes());
        chunk_area.extend_from_slice(&[0, 0, 0, 0]);
        let fmt_bytes = unsafe {
            core::slice::from_raw_parts(
                &format as *const WAVEFORMATEX as *const u8,
                core::mem::size_of::<WAVEFORMATEX>(),
            )
        };
        chunk_area.extend_from_slice(b"fmt ");
        chunk_area.extend_from_slice(&(fmt_bytes.len() as u32).to_le_bytes());
        chunk_area.extend_from_slice(fmt_bytes);
        chunk_area.extend_from_slice(b"data");
        chunk_area.extend_from_slice(&2u32.to_le_bytes());
        chunk_area.extend_from_slice(&[1, 2]);
        let remaining = chunk_area.len() as u32;
        let mut size = 0u32;
        let fmt_pos = FindWaveChunk(&chunk_area, &mut size, remaining, b"fmt ").unwrap();
        assert_eq!(size, core::mem::size_of::<WAVEFORMATEX>() as u32);
        let data_pos = FindWaveChunk(&chunk_area, &mut size, remaining, b"data").unwrap();
        assert_eq!(size, 2);
        assert_eq!(&chunk_area[data_pos..data_pos + 2], &[1, 2]);
        assert!(FindWaveChunk(&chunk_area, &mut size, remaining, b"miss").is_none());
        assert!(fmt_pos < data_pos);
    }

    #[test]
    fn parse_bgm_format_table_roundtrip() {
        let mut formats = Vec::new();
        for i in 0..2 {
            let mut entry = ThBgmFormat::new();
            let name = if i == 0 { b"th10_01\0" } else { b"th10_02\0" };
            entry.name[..name.len()].copy_from_slice(name);
            entry.startOffset = 100 * i;
            entry.preloadAllocSize = 1000 + i as u32;
            entry.introLength = 10;
            entry.totalLength = 2000;
            entry.format.nSamplesPerSec = 44100;
            formats.push(entry);
        }
        let bytes = unsafe {
            core::slice::from_raw_parts(
                formats.as_ptr() as *const u8,
                formats.len() * core::mem::size_of::<ThBgmFormat>(),
            )
        };
        let parsed = ParseBgmFormatTable(bytes);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[1].startOffset, 100);
        assert_eq!(parsed[1].preloadAllocSize, 1001);
        assert_eq!(parsed[1].format.nSamplesPerSec, 44100);
        assert_eq!(&parsed[0].name[..8], b"th10_01\0");
    }

    #[test]
    fn load_sound_sample_parses_wav_and_creates_buffer() {
        let _guard = lock();
        unsafe {
            reset_audio_backend();
            let mut player = SoundPlayerView::zeroed();
            player.manager = 1;
            let data = wav_bytes(&[10, 20, 30, 40]);
            let handle = sound_data_alloc(data);
            player.soundFileData[0] = handle;
            assert_eq!(player.LoadSoundSample(0, "se_test.wav"), 0);
            let buffer = player.soundBuffers[0];
            assert_ne!(buffer, 0);
            let stub = stub_audio_backend();
            let entry = stub.buffers.get(&buffer).unwrap();
            assert_eq!(entry.data.len(), 4);
            assert_eq!(&entry.data[..], &[10, 20, 30, 40]);
            assert_eq!(entry.desc.lpwfxFormat.nSamplesPerSec, 22050);
            assert_eq!(player.soundFileData[0], 0);
        }
    }

    #[test]
    fn load_sound_sample_rejects_non_riff() {
        let _guard = lock();
        unsafe {
            reset_audio_backend();
            let mut player = SoundPlayerView::zeroed();
            player.manager = 1;
            let handle = sound_data_alloc(b"not a wave".to_vec());
            player.soundFileData[0] = handle;
            assert_eq!(player.LoadSoundSample(0, "bad.wav"), -1);
            assert_eq!(player.soundBuffers[0], 0);
        }
    }

    #[test]
    fn queue_command_fills_31_slots_and_drops_when_full() {
        let mut player = SoundPlayerView::zeroed();
        unsafe {
            for i in 0..31 {
                player.QueueCommand("dummy", 2, i);
            }
            assert_eq!(player.commandQueue[0].opcode, 2);
            assert_eq!(player.commandQueue[30].argument, 30);
            assert_eq!(player.commandQueue[31].opcode, 0);
            player.QueueCommand("ignored", 3, 99);
            assert_eq!(player.commandQueue[0].argument, 0);
            assert_eq!(player.commandQueue[30].argument, 30);
            assert_eq!(player.commandQueue[31].opcode, 0);
            assert!(fixed_cstr_eq(&player.commandQueue[0].path, "dummy"));
        }
    }

    #[test]
    fn process_queues_set_volume_removes_command_and_returns_next() {
        let _guard = lock();
        unsafe {
            reset_audio_backend();
            let mut player = SoundPlayerView::zeroed();
            player.manager = 1;
            player.bgmVolume = 77;
            player.QueueCommand("dummy", SOUND_COMMAND_SET_BGM_VOLUME, 0);
            player.QueueCommand("dummy", SOUND_COMMAND_STOP_BGM, 0);
            assert_eq!(player.commandQueue[0].opcode, SOUND_COMMAND_SET_BGM_VOLUME);
            // SET_BGM_VOLUME with no bgm still removes the command.
            assert_eq!(player.ProcessQueues(), SOUND_COMMAND_STOP_BGM);
            assert_eq!(player.commandQueue[0].opcode, SOUND_COMMAND_STOP_BGM);
            assert_eq!(player.commandQueue[1].opcode, SOUND_COMMAND_NONE);
        }
    }

    #[test]
    fn process_queues_preload_step_waits_when_option_set() {
        let _guard = lock();
        unsafe {
            reset_audio_backend();
            let mut player = SoundPlayerView::zeroed();
            player.manager = 1;
            let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
            let prev_options = (*supervisor).configuration.options;
            (*supervisor).configuration.options |= 0x10;
            player.QueueCommand("bgm/x.wav", SOUND_COMMAND_PRELOAD_BGM, 0);
            player.commandQueue[0].step = 4;
            assert_eq!(player.ProcessQueues(), SOUND_COMMAND_PRELOAD_BGM);
            assert_eq!(player.commandQueue[0].step, 5);
            // Step 0 is processed (and removed) even with the option set.
            player.commandQueue[0].step = 0;
            player.QueueCommand("dummy", SOUND_COMMAND_STOP_BGM, 0);
            assert_eq!(player.ProcessQueues(), SOUND_COMMAND_STOP_BGM);
            (*supervisor).configuration.options = prev_options;
        }
    }

    #[test]
    fn process_queues_sfx_queue_mixes_pan_and_plays_duplicate() {
        let _guard = lock();
        unsafe {
            reset_audio_backend();
            let mut player = SoundPlayerView::zeroed();
            player.manager = 1;
            player.sfxVolume = 100;
            let desc = SoundBufferDesc::new();
            let buffer = audio_backend().create_sound_buffer(&desc).unwrap();
            player.duplicateSoundBuffers[0] = buffer;
            player.soundQueue[0] = 0;
            player.soundQueue[1] = -1; // queue terminator
            player.soundQueueRequestCounts[0] = 2;
            player.soundQueuePanData[0][0] = 10;
            player.soundQueuePanData[0][1] = 20;
            let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
            let prev_unknown = (*supervisor).configuration.unknown01C;
            (*supervisor).configuration.unknown01C = 1;
            let globalOwner = sound_owner_ptr();
            let prev_sfx = (*globalOwner).sfxVolume;
            (*globalOwner).sfxVolume = 100;
            let _ = player.ProcessQueues();
            (*globalOwner).sfxVolume = prev_sfx;
            (*supervisor).configuration.unknown01C = prev_unknown;
            assert_eq!(player.soundQueue[0], -1);
            assert_eq!(player.soundQueueRequestCounts[0], 0);
            let stub = stub_audio_backend();
            let entry = stub.buffers.get(&buffer).unwrap();
            assert_eq!(entry.pan, 15);
            assert!(entry.playing);
            // volume: cue 0 is -1900; scale=1 at sfxVolume=100 -> -1900.
            assert_eq!(entry.volume, -1900);
        }
    }

    #[test]
    fn service_bgm_fades_advances_and_stops() {
        let _guard = lock();
        unsafe {
            reset_audio_backend();
            let mut player = SoundPlayerView::zeroed();
            player.manager = 1;
            let mut format = ThBgmFormat::new();
            format.totalLength = 4;
            let format_ptr = &mut format as *mut ThBgmFormat;
            let mut sampleData = [1u8, 2, 3, 4];
            let mut wave = Box::new(CWaveFile::new());
            wave.OpenFromMemory(sampleData.as_mut_ptr(), 4, format_ptr, 0);
            let desc = SoundBufferDesc::new();
            let buffer = audio_backend().create_sound_buffer(&desc).unwrap();
            let mut sound = CSound::new(&[buffer], 0, 1, wave);
            sound.m_iFadeType = 1;
            sound.m_iCurFadeProgress = 2;
            sound.m_iTotalFade = 2;
            player.bgm = sound_alloc(sound);
            let prev_volume = g_FrontEndSoundBgmVolume;
            g_FrontEndSoundBgmVolume = 100;
            player.ServiceBgmFades();
            {
                let sound = sound_get(player.bgm).unwrap();
                assert_eq!(sound.m_iCurFadeProgress, 1);
                assert_eq!(sound.m_iFadeType, 1);
            }
            player.ServiceBgmFades();
            {
                let sound = sound_get(player.bgm).unwrap();
                assert_eq!(sound.m_iCurFadeProgress, 0);
                assert_eq!(sound.m_iFadeType, 0);
            }
            let stub = stub_audio_backend();
            assert!(!stub.buffers.get(&buffer).unwrap().playing);
            g_FrontEndSoundBgmVolume = prev_volume;
            sound_release(player.bgm);
        }
    }
}
