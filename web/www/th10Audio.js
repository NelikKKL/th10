// WebAudio bridge for the TH10 Rust/wasm port (JS namespace `th10Audio`).
//
// The Rust side (Sound.rs: WebAudioBackend) mirrors DirectSound buffer
// semantics: handles are u32 ids allocated in Rust, buffers are byte arrays
// filled through buffer_lock/buffer_unlock (raw PCM or a RIFF/WAVE file) and
// playback uses DirectSound units:
//   volume: hundredths of dB, 0 = full scale, -10000 = silence
//   pan:    hundredths of dB, 0 = center, -10000 = left, +10000 = right
//   position: bytes inside the buffer
//
// Two playback modes are supported:
//   * static buffers (sound effects, duplicated playback buffers): the PCM is
//     converted to an AudioBuffer and played with AudioBufferSourceNode +
//     GainNode + StereoPannerNode. Several buffers can play at once.
//   * streaming buffers (thbgm.dat / BGM): Rust fills a ring buffer of ~4
//     seconds in 0.25 s chunks (SoundPlayerView::BgmPlayerThread pumped from
//     the game loop). A ScriptProcessorNode reads the ring at the play cursor
//     and reports it through getPosition so Rust knows when to refill a slot.
//
// The AudioContext is created lazily on the first play/resume call. Browsers
// require a user gesture before audio can start, so resumeContext() is invoked
// from play() and also attached to the first keyboard/pointer gesture when a
// DOM is present. app.js may additionally call th10Audio.resumeContext() on
// its own input handlers.

(function () {
  'use strict';

  const DSBVOLUME_MIN = -10000;
  const DSBCAPS_PRIMARYBUFFER = 0x0000_0001;
  const DSBCAPS_CTRLPOSITIONNOTIFY = 0x0000_0100;
  const MAX_TRACKED_HANDLES = 4096;

  let ctx = null;
  let masterGain = null;
  let buffers = new Map(); // handle (u32) -> entry
  let warnings = 0;

  function warn(message, error) {
    if (warnings < 32) {
      warnings += 1;
      if (typeof console !== 'undefined' && console.warn) {
        if (error !== undefined) console.warn('[th10Audio] ' + message, error);
        else console.warn('[th10Audio] ' + message);
      }
    }
  }

  function ensureContext() {
    if (ctx) return ctx;
    try {
      const Ctor = globalThis.AudioContext || globalThis.webkitAudioContext;
      if (!Ctor) {
        warn('WebAudio is not supported by this browser');
        return null;
      }
      try {
        // TH10 BGM PCM is 44.1 kHz (thbgm.fmt); matching the context rate keeps
        // the streaming ring path a straight 1:1 copy.
        ctx = new Ctor({ sampleRate: 44100, latencyHint: 'interactive' });
      } catch (_) {
        ctx = new Ctor();
      }
      masterGain = ctx.createGain();
      masterGain.gain.value = 1.0;
      masterGain.connect(ctx.destination);
    } catch (error) {
      warn('failed to create AudioContext', error);
      ctx = null;
      masterGain = null;
    }
    return ctx;
  }

  function resumeContext() {
    const C = ensureContext();
    if (!C) return;
    try {
      if (C.state === 'suspended' && typeof C.resume === 'function') {
        const promise = C.resume();
        if (promise && typeof promise.catch === 'function') {
          promise.catch(() => {});
        }
      }
    } catch (_) {
      // Autoplay policy: will retry on the next user gesture.
    }
  }

  function dsbToGain(volumeDsb) {
    if (typeof volumeDsb !== 'number' || !isFinite(volumeDsb)) return 1;
    if (volumeDsb <= DSBVOLUME_MIN) return 0;
    const db = volumeDsb / 100;
    const gain = Math.pow(10, db / 20);
    return Math.max(0, Math.min(4, gain));
  }

  function dsbPanToUnit(panDsb) {
    if (typeof panDsb !== 'number' || !isFinite(panDsb)) return 0;
    return Math.max(-1, Math.min(1, panDsb / 10000));
  }

  function makePanner(entry, gain) {
    const C = ctx;
    if (!C || typeof C.createStereoPanner !== 'function') return null;
    try {
      const node = C.createStereoPanner();
      node.pan.value = dsbPanToUnit(entry.panDsb);
      return node;
    } catch (_) {
      return null;
    }
  }

  function computedBytesPerFrame(formatTag, channels, bitsPerSample, blockAlign) {
    const ch = channels > 0 ? channels : 1;
    const bps = bitsPerSample > 0 ? bitsPerSample : 16;
    const bpf = Math.floor((bps / 8) * ch);
    if (blockAlign > 0) return blockAlign;
    return bpf > 0 ? bpf : ch * 2;
  }

  function makeEntry(handle, flags, bufferBytes, formatTag, channels, sampleRate, bitsPerSample, blockAlign) {
    const bytes = bufferBytes >>> 0;
    const streaming = (flags & DSBCAPS_CTRLPOSITIONNOTIFY) !== 0;
    const isPrimary = (flags & DSBCAPS_PRIMARYBUFFER) !== 0;
    const fTag = formatTag >>> 0;
    const ch = (channels >>> 0) || 1;
    const rate = (sampleRate >>> 0) || 44100;
    const bits = (bitsPerSample >>> 0) || 16;
    const bpf = computedBytesPerFrame(fTag, ch, bits, (blockAlign >>> 0));
    return {
      handle,
      flags: flags >>> 0,
      streaming,
      isPrimary,
      bufferBytes: bytes,
      formatTag: fTag,
      channels: ch,
      sampleRate: rate,
      bitsPerSample: bits,
      blockAlign: bpf,
      bytesPerFrame: bpf,
      pcm: new Uint8Array(bytes),
      dirty: true,
      // static decoding
      audioBuffer: null,
      riffDecoded: false,
      decodePending: false,
      decodeFailed: false,
      pendingPlay: null,
      // static playback
      source: null,
      gainNode: null,
      panNode: null,
      playing: false,
      looping: false,
      volumeDsb: 0,
      panDsb: 0,
      positionBytes: 0,
      startCtxTime: 0,
      startOffsetBytes: 0,
      playToken: 0,
      playSampleRate: rate,
      playBytesPerFrame: bpf,
      playTotalBytes: bytes,
      // streaming playback
      streamNode: null,
      streamGain: null,
      streamPan: null,
      streamPos: 0,
    };
  }

  function clampStreamPos(entry) {
    const size = entry.pcm ? entry.pcm.length : 0;
    if (size <= 0) {
      entry.streamPos = 0;
      return;
    }
    if (entry.streamPos >= size || entry.streamPos < 0 || !isFinite(entry.streamPos)) {
      entry.streamPos = ((entry.streamPos % size) + size) % size;
      if (!isFinite(entry.streamPos)) entry.streamPos = 0;
    }
  }

  // -------------------------------------------------------------------------
  // Buffer management (called from Rust WebAudioBackend)
  // -------------------------------------------------------------------------

  function createBuffer(handle, flags, bufferBytes, formatTag, channels, sampleRate, bitsPerSample, blockAlign) {
    handle = handle >>> 0;
    if (!handle) return;
    const previous = buffers.get(handle);
    if (previous) releaseBuffer(handle);
    if (buffers.size >= MAX_TRACKED_HANDLES) {
      warn('too many audio buffers; ignoring handle ' + handle);
      return;
    }
    buffers.set(handle, makeEntry(handle, flags, bufferBytes, formatTag, channels, sampleRate, bitsPerSample, blockAlign));
  }

  function setBufferData(handle, offset, data) {
    handle = handle >>> 0;
    const entry = buffers.get(handle);
    if (!entry || !data) return;
    const src = data instanceof Uint8Array ? data : new Uint8Array(data);
    if (!src.length) return;
    const off = offset >>> 0;
    if (entry.pcm.length === 0) {
      // Dynamic buffer (no dwBufferBytes given): grow as needed.
      const needed = off + src.length;
      const grown = new Uint8Array(needed);
      grown.set(entry.pcm);
      entry.pcm = grown;
      entry.bufferBytes = needed;
    }
    const size = entry.pcm.length;
    if (size <= 0) return;
    let pos = off % size;
    let written = 0;
    while (written < src.length) {
      const chunk = Math.min(src.length - written, size - pos);
      entry.pcm.set(src.subarray(written, written + chunk), pos);
      written += chunk;
      pos += chunk;
      if (pos >= size) pos = 0;
    }
    entry.dirty = true;
    if (entry.streaming) {
      if (!entry.playing) {
        // Nothing to do: the ring is read when playback starts/resumes.
      }
    }
  }

  function duplicateBuffer(dst, src) {
    dst = dst >>> 0;
    src = src >>> 0;
    const source = buffers.get(src);
    if (!source) return false;
    const copy = makeEntry(
      dst,
      source.flags,
      source.pcm ? source.pcm.length : source.bufferBytes,
      source.formatTag,
      source.channels,
      source.sampleRate,
      source.bitsPerSample,
      source.bytesPerFrame
    );
    copy.streaming = source.streaming;
    copy.isPrimary = source.isPrimary;
    if (source.pcm && source.pcm.length) {
      copy.pcm.set(source.pcm);
    }
    copy.volumeDsb = source.volumeDsb;
    copy.panDsb = source.panDsb;
    copy.dirty = true;
    buffers.set(dst, copy);
    return true;
  }

  function releaseBuffer(handle) {
    handle = handle >>> 0;
    const entry = buffers.get(handle);
    if (!entry) return;
    entry.playing = false;
    entry.pendingPlay = null;
    stopStatic(entry, true);
    stopStream(entry);
    buffers.delete(handle);
  }

  // -------------------------------------------------------------------------
  // PCM decoding (static buffers)
  // -------------------------------------------------------------------------

  function looksLikeRiff(pcm) {
    if (!pcm || pcm.length < 12) return false;
    return (
      pcm[0] === 0x52 && pcm[1] === 0x49 && pcm[2] === 0x46 && pcm[3] === 0x46 && // RIFF
      pcm[8] === 0x57 && pcm[9] === 0x41 && pcm[10] === 0x56 && pcm[11] === 0x45 // WAVE
    );
  }

  function readSample(view, formatTag, bitsPerSample, byteOffset) {
    const sampleBytes = Math.max(1, Math.floor(bitsPerSample / 8));
    if (byteOffset < 0 || byteOffset + sampleBytes > view.byteLength) return 0;
    switch (bitsPerSample) {
      case 8:
        return (view.getUint8(byteOffset) - 128) / 128;
      case 16:
        return view.getInt16(byteOffset, true) / 32768;
      case 24: {
        const b0 = view.getUint8(byteOffset);
        const b1 = view.getUint8(byteOffset + 1);
        const b2 = view.getUint8(byteOffset + 2);
        let value = b0 | (b1 << 8) | (b2 << 16);
        if (value & 0x800000) value |= ~0xffffff;
        return value / 8388608;
      }
      case 32:
        if (formatTag === 3) return view.getFloat32(byteOffset, true);
        return view.getInt32(byteOffset, true) / 2147483648;
      default:
        return 0;
    }
  }

  function pcmToAudioBuffer(entry) {
    const C = ensureContext();
    if (!C) return null;
    const bits = entry.bitsPerSample > 0 ? entry.bitsPerSample : 16;
    const channels = Math.max(1, Math.min(32, entry.channels || 1));
    const bytesPerSample = Math.max(1, Math.floor(bits / 8));
    const bytesPerFrame = bytesPerSample * channels;
    const frames = Math.floor(entry.pcm.length / bytesPerFrame);
    if (frames <= 0) return null;
    const sampleRate = entry.sampleRate > 0 ? entry.sampleRate : 44100;
    let buffer;
    try {
      buffer = C.createBuffer(channels, frames, sampleRate);
    } catch (error) {
      warn('createBuffer failed (rate=' + sampleRate + ', ch=' + channels + ')', error);
      return null;
    }
    const view = new DataView(entry.pcm.buffer, entry.pcm.byteOffset, entry.pcm.byteLength);
    for (let ch = 0; ch < channels; ch += 1) {
      const out = buffer.getChannelData(ch);
      const base = ch * bytesPerSample;
      for (let i = 0; i < frames; i += 1) {
        out[i] = readSample(view, entry.formatTag, bits, base + i * bytesPerFrame);
      }
    }
    return buffer;
  }

  function applyPlayParamsFromRaw(entry) {
    entry.playSampleRate = entry.sampleRate > 0 ? entry.sampleRate : 44100;
    entry.playBytesPerFrame = entry.bytesPerFrame > 0 ? entry.bytesPerFrame : 4;
    const frames = Math.floor(entry.pcm.length / entry.playBytesPerFrame);
    entry.playTotalBytes = Math.max(1, frames * entry.playBytesPerFrame);
  }

  function applyPlayParamsFromDecoded(entry, audioBuffer) {
    // Positions stay in bytes; decoded buffers are represented as 16-bit PCM
    // equivalents so byte <-> seconds conversion stays consistent.
    entry.playSampleRate = audioBuffer.sampleRate || entry.sampleRate || 44100;
    entry.playBytesPerFrame = 2 * Math.max(1, audioBuffer.numberOfChannels);
    const frames = Math.max(1, Math.round(audioBuffer.duration * entry.playSampleRate));
    entry.playTotalBytes = frames * entry.playBytesPerFrame;
  }

  function ensureAudioBuffer(entry) {
    if (entry.audioBuffer && !entry.dirty) return true;
    if (entry.decodeFailed) return false;
    if (!entry.pcm || entry.pcm.length === 0) return false;

    if (looksLikeRiff(entry.pcm)) {
      if (entry.decodePending) return false;
      const C = ensureContext();
      if (!C || typeof C.decodeAudioData !== 'function') {
        entry.decodeFailed = true;
        return false;
      }
      entry.decodePending = true;
      const bytes = entry.pcm;
      const copy = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
      try {
        const promise = C.decodeAudioData(copy);
        if (!promise || typeof promise.then !== 'function') {
          entry.decodePending = false;
          entry.decodeFailed = true;
          return false;
        }
        promise.then(
          (audioBuffer) => {
            entry.decodePending = false;
            if (!buffers.has(entry.handle) || buffers.get(entry.handle) !== entry) return;
            entry.audioBuffer = audioBuffer;
            entry.riffDecoded = true;
            entry.dirty = false;
            applyPlayParamsFromDecoded(entry, audioBuffer);
            if (entry.pendingPlay !== null) {
              const loop = entry.pendingPlay;
              entry.pendingPlay = null;
              startStaticFromBuffer(entry, loop);
            }
          },
          (error) => {
            entry.decodePending = false;
            entry.decodeFailed = true;
            entry.pendingPlay = null;
            warn('decodeAudioData failed for handle ' + entry.handle, error);
          }
        );
      } catch (error) {
        entry.decodePending = false;
        entry.decodeFailed = true;
        warn('decodeAudioData threw for handle ' + entry.handle, error);
      }
      return false;
    }

    const audioBuffer = pcmToAudioBuffer(entry);
    if (!audioBuffer) return false;
    entry.audioBuffer = audioBuffer;
    entry.riffDecoded = false;
    entry.dirty = false;
    applyPlayParamsFromRaw(entry);
    return true;
  }

  // -------------------------------------------------------------------------
  // Static playback (AudioBufferSourceNode)
  // -------------------------------------------------------------------------

  function disconnectChain(entry) {
    if (entry.source) {
      entry.source.onended = null;
      try { entry.source.disconnect(); } catch (_) {}
      entry.source = null;
    }
    if (entry.gainNode) {
      try { entry.gainNode.disconnect(); } catch (_) {}
      entry.gainNode = null;
    }
    if (entry.panNode) {
      try { entry.panNode.disconnect(); } catch (_) {}
      entry.panNode = null;
    }
  }

  function staticPositionBytes(entry) {
    const C = ctx;
    const total = entry.playTotalBytes > 0 ? entry.playTotalBytes : (entry.pcm ? entry.pcm.length : 0);
    if (!entry.playing || !C || !entry.source) {
      if (total > 0) return ((entry.positionBytes % total) + total) % total;
      return entry.positionBytes;
    }
    const rate = entry.playSampleRate || 44100;
    const bpf = entry.playBytesPerFrame || 4;
    const elapsed = Math.max(0, C.currentTime - entry.startCtxTime);
    let pos = entry.startOffsetBytes + elapsed * rate * bpf;
    if (entry.looping && total > 0) {
      pos = ((pos % total) + total) % total;
    } else if (total > 0) {
      pos = Math.min(pos, total);
    }
    return Math.max(0, Math.floor(pos));
  }

  function stopStatic(entry, releasePosition) {
    if (!entry.source) {
      if (!releasePosition && entry.playing) {
        entry.positionBytes = staticPositionBytes(entry);
      }
      entry.playing = false;
      return;
    }
    const pos = staticPositionBytes(entry);
    entry.playToken += 1;
    disconnectChain(entry);
    entry.playing = false;
    entry.positionBytes = pos;
  }

  function startStaticFromBuffer(entry, loop) {
    const C = ensureContext();
    if (!C) return false;
    const buffer = entry.audioBuffer;
    if (!buffer) return false;
    // Restarting a playing buffer: keep the cursor like DirectSound Play does.
    if (entry.source) stopStatic(entry, false);
    const total = entry.playTotalBytes > 0 ? entry.playTotalBytes : 1;
    let pos = entry.positionBytes;
    if (!isFinite(pos) || pos < 0) pos = 0;
    pos = Math.floor(pos) % total;
    if (pos < 0) pos += total;
    const bpf = entry.playBytesPerFrame > 0 ? entry.playBytesPerFrame : 4;
    const rate = entry.playSampleRate > 0 ? entry.playSampleRate : 44100;
    const rawOffset = pos / (bpf * rate);
    const offsetSec = Math.max(0, Math.min(Math.max(0, buffer.duration - 1e-6), rawOffset));

    const source = C.createBufferSource();
    source.buffer = buffer;
    source.loop = !!loop;

    const gain = C.createGain();
    gain.gain.value = dsbToGain(entry.volumeDsb);
    const pan = makePanner(entry, gain);
    source.connect(gain);
    if (pan) {
      gain.connect(pan);
      pan.connect(masterGain);
    } else {
      gain.connect(masterGain);
    }

    entry.source = source;
    entry.gainNode = gain;
    entry.panNode = pan;
    entry.startCtxTime = C.currentTime;
    entry.startOffsetBytes = pos;
    entry.positionBytes = pos;
    entry.looping = !!loop;
    entry.playing = true;
    entry.playToken += 1;
    const token = entry.playToken;
    source.onended = () => {
      if (entry.playToken !== token || entry.source !== source) return;
      entry.source = null;
      entry.playing = false;
      entry.positionBytes = 0;
      // Defer disconnecting gain/pan until after the callback returns.
      const gainNode = entry.gainNode;
      const panNode = entry.panNode;
      entry.gainNode = null;
      entry.panNode = null;
      if (gainNode) { try { gainNode.disconnect(); } catch (_) {} }
      if (panNode) { try { panNode.disconnect(); } catch (_) {} }
    };
    try {
      source.start(0, offsetSec);
    } catch (error) {
      warn('AudioBufferSourceNode.start failed for handle ' + entry.handle, error);
      const active = entry.source === source;
      if (active) disconnectChain(entry);
      entry.playing = false;
      return false;
    }
    resumeContext();
    return true;
  }

  function playStatic(entry, loop) {
    if (!ensureAudioBuffer(entry)) {
      if (entry.decodePending) {
        entry.pendingPlay = !!loop;
        return true;
      }
      return false;
    }
    return startStaticFromBuffer(entry, loop);
  }

  // -------------------------------------------------------------------------
  // Streaming playback (ScriptProcessorNode reading the PCM ring)
  // -------------------------------------------------------------------------

  function stopStream(entry) {
    const node = entry.streamNode;
    entry.streamNode = null;
    if (node) {
      node.onaudioprocess = null;
      try { node.disconnect(); } catch (_) {}
    }
    const gain = entry.streamGain;
    entry.streamGain = null;
    if (gain) { try { gain.disconnect(); } catch (_) {} }
    const pan = entry.streamPan;
    entry.streamPan = null;
    if (pan) { try { pan.disconnect(); } catch (_) {} }
  }

  function silenceOutput(outputBuffer) {
    for (let c = 0; c < outputBuffer.numberOfChannels; c += 1) {
      outputBuffer.getChannelData(c).fill(0);
    }
  }

  function processStream(entry, event) {
    const outputBuffer = event.outputBuffer;
    if (!entry.playing || !entry.pcm || entry.pcm.length === 0) {
      silenceOutput(outputBuffer);
      return;
    }
    const C = ctx;
    if (!C) {
      silenceOutput(outputBuffer);
      return;
    }
    const outCh = outputBuffer.numberOfChannels;
    const inCh = Math.max(1, entry.channels || 2);
    const bits = entry.bitsPerSample > 0 ? entry.bitsPerSample : 16;
    const sampleBytes = Math.max(1, Math.floor(bits / 8));
    const inBPF = sampleBytes * inCh;
    const size = entry.pcm.length;
    if (inBPF <= 0 || size < inBPF) {
      silenceOutput(outputBuffer);
      return;
    }
    const frames = outputBuffer.length;
    const outRate = C.sampleRate || 44100;
    const inRate = entry.sampleRate > 0 ? entry.sampleRate : 44100;
    const step = inRate / outRate; // source frames per output frame
    const view = new DataView(entry.pcm.buffer, entry.pcm.byteOffset, entry.pcm.byteLength);
    const outs = [];
    for (let c = 0; c < outCh; c += 1) outs.push(outputBuffer.getChannelData(c));

    clampStreamPos(entry);
    for (let i = 0; i < frames; i += 1) {
      let frameStart = Math.floor(entry.streamPos / inBPF) * inBPF;
      if (frameStart >= size) frameStart %= size;
      if (outCh === 1) {
        if (inCh === 1) {
          outs[0][i] = readSample(view, entry.formatTag, bits, frameStart);
        } else {
          let sum = 0;
          for (let c = 0; c < inCh; c += 1) {
            sum += readSample(view, entry.formatTag, bits, frameStart + c * sampleBytes);
          }
          outs[0][i] = sum / inCh;
        }
      } else {
        for (let c = 0; c < outCh; c += 1) {
          const ic = Math.min(c, inCh - 1);
          outs[c][i] = readSample(view, entry.formatTag, bits, frameStart + ic * sampleBytes);
        }
      }
      entry.streamPos += step * inBPF;
      if (entry.streamPos >= size) {
        entry.streamPos -= size * Math.floor(entry.streamPos / size);
      }
    }
  }

  function startStream(entry, loop) {
    const C = ensureContext();
    if (!C) return false;
    stopStream(entry);
    const outCh = Math.max(1, Math.min(2, entry.channels || 2));
    let node = null;
    try {
      node = C.createScriptProcessor(4096, 0, outCh);
    } catch (_) {
      try {
        node = C.createScriptProcessor(4096, 1, outCh);
      } catch (error) {
        warn('ScriptProcessorNode is unavailable', error);
        return false;
      }
    }
    const gain = C.createGain();
    gain.gain.value = dsbToGain(entry.volumeDsb);
    const pan = makePanner(entry, gain);
    node.connect(gain);
    if (pan) {
      gain.connect(pan);
      pan.connect(masterGain);
    } else {
      gain.connect(masterGain);
    }
    entry.streamNode = node;
    entry.streamGain = gain;
    entry.streamPan = pan;
    entry.looping = !!loop;
    entry.playing = true;
    node.onaudioprocess = (event) => processStream(entry, event);
    resumeContext();
    return true;
  }

  // -------------------------------------------------------------------------
  // DirectSound-style API (names match Rust extern declarations)
  // -------------------------------------------------------------------------

  function play(handle, volume, pan, looping) {
    handle = handle >>> 0;
    const entry = buffers.get(handle);
    if (!entry) return false;
    if (typeof volume === 'number') entry.volumeDsb = volume;
    if (typeof pan === 'number') entry.panDsb = pan;
    if (entry.isPrimary || !entry.pcm || entry.pcm.length === 0) return true;
    if (entry.streaming) {
      return startStream(entry, !!looping);
    }
    return playStatic(entry, !!looping);
  }

  function stop(handle) {
    handle = handle >>> 0;
    const entry = buffers.get(handle);
    if (!entry) return;
    if (entry.streaming) {
      stopStream(entry);
      clampStreamPos(entry);
      entry.playing = false;
    } else {
      stopStatic(entry, false);
    }
  }

  // Pause alias: DirectSound pause == stop keeping the cursor.
  function pause(handle) {
    stop(handle);
  }

  function isPlaying(handle) {
    const entry = buffers.get(handle >>> 0);
    return !!(entry && entry.playing);
  }

  function setVolume(handle, volume) {
    const entry = buffers.get(handle >>> 0);
    if (!entry) return;
    entry.volumeDsb = volume;
    const gain = entry.streaming ? entry.streamGain : entry.gainNode;
    if (gain && ctx) {
      const target = dsbToGain(volume);
      try {
        // Short ramp avoids clicks while ServiceBgmFades / ProcessQueues update
        // the volume every frame.
        if (typeof gain.gain.setTargetAtTime === 'function') {
          gain.gain.setTargetAtTime(target, ctx.currentTime, 0.012);
        } else {
          gain.gain.value = target;
        }
      } catch (_) {
        gain.gain.value = target;
      }
    }
  }

  function setPan(handle, pan) {
    const entry = buffers.get(handle >>> 0);
    if (!entry) return;
    entry.panDsb = pan;
    const panNode = entry.streaming ? entry.streamPan : entry.panNode;
    if (panNode && ctx) {
      const target = dsbPanToUnit(pan);
      try {
        if (typeof panNode.pan.setTargetAtTime === 'function') {
          panNode.pan.setTargetAtTime(target, ctx.currentTime, 0.012);
        } else {
          panNode.pan.value = target;
        }
      } catch (_) {
        panNode.pan.value = target;
      }
    }
  }

  function setPosition(handle, position) {
    handle = handle >>> 0;
    const entry = buffers.get(handle);
    if (!entry) return;
    const pos = position >>> 0;
    if (entry.streaming) {
      const size = entry.pcm ? entry.pcm.length : 0;
      if (size > 0) entry.streamPos = pos % size;
      else entry.streamPos = 0;
      return;
    }
    const total = entry.playTotalBytes > 0 ? entry.playTotalBytes : (entry.pcm ? entry.pcm.length : 0);
    entry.positionBytes = total > 0 ? pos % total : pos;
    if (entry.playing) {
      // DirectSound keeps playing from the new cursor.
      const loop = entry.looping;
      stopStatic(entry, false);
      entry.positionBytes = total > 0 ? pos % total : pos;
      if (entry.audioBuffer) startStaticFromBuffer(entry, loop);
    }
  }

  function getPosition(handle) {
    handle = handle >>> 0;
    const entry = buffers.get(handle);
    if (!entry) return 0;
    if (entry.streaming) {
      const size = entry.pcm ? entry.pcm.length : 0;
      if (size <= 0) return 0;
      clampStreamPos(entry);
      return (Math.floor(entry.streamPos) % size) >>> 0;
    }
    const pos = staticPositionBytes(entry);
    return (pos >>> 0) >>> 0;
  }

  function fadeOut(handle, seconds) {
    const entry = buffers.get(handle >>> 0);
    if (!entry || !ctx) return;
    const gain = entry.streaming ? entry.streamGain : entry.gainNode;
    if (!gain) return;
    try {
      const now = ctx.currentTime;
      const duration = Math.max(0, Number(seconds) || 0);
      const current = gain.gain.value;
      gain.gain.cancelScheduledValues(now);
      gain.gain.setValueAtTime(current, now);
      gain.gain.linearRampToValueAtTime(0, now + duration);
    } catch (_) {
      // Ignore: Sound.rs normally fades through per-frame SetVolume calls.
    }
  }

  function setMasterVolume(gainValue) {
    ensureContext();
    if (masterGain) masterGain.gain.value = Math.max(0, Math.min(4, gainValue));
  }

  function getContextState() {
    return ctx ? ctx.state : 'uninitialized';
  }

  const api = {
    createBuffer,
    setBufferData,
    duplicateBuffer,
    releaseBuffer,
    play,
    stop,
    pause,
    isPlaying,
    setVolume,
    setPan,
    setPosition,
    getPosition,
    fadeOut,
    resumeContext,
    resume: resumeContext,
    setMasterVolume,
    getContextState,
  };

  globalThis.th10Audio = api;

  // Autoplay unlock: resume the AudioContext on the first user gesture even
  // if app.js does not call resumeContext() explicitly.
  if (typeof window !== 'undefined' && typeof window.addEventListener === 'function') {
    const unlock = () => {
      resumeContext();
      if (ctx && ctx.state === 'running') {
        try {
          window.removeEventListener('keydown', unlock, true);
          window.removeEventListener('pointerdown', unlock, true);
          window.removeEventListener('mousedown', unlock, true);
          window.removeEventListener('touchstart', unlock, true);
        } catch (_) {}
      }
    };
    window.addEventListener('keydown', unlock, true);
    window.addEventListener('pointerdown', unlock, true);
    window.addEventListener('mousedown', unlock, true);
    window.addEventListener('touchstart', unlock, true);
  }
})();
