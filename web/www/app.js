import init, {
  web_init,
  web_register_file,
  web_register_stream_file,
  web_load_archive_bytes,
  web_load_main_archive,
  web_vfs_list_files,
  web_set_key_state,
  web_clear_keyboard_state,
  web_start,
  web_tick,
  web_diag,
  web_error_log,
} from './pkg/th10_web.js';

const statusEl = document.getElementById('status');
const archiveFileEl = document.getElementById('archive-file');

function setStatus(text, kind = '') {
  statusEl.textContent = text;
  statusEl.className = `status ${kind}`;
}

// ---------------------------------------------------------------------------
// Non-blocking game loop: one wasm frame per requestAnimationFrame.
// ---------------------------------------------------------------------------

let gameRunning = false;
let rafId = 0;
let lastFrameTime = 0;
let frameCounter = 0;
let accumulator = 0;
let tickTotal = 0;
const FRAME_MS = 1000 / 60;

function stopGameLoop() {
  gameRunning = false;
  document.body.classList.remove('playing');
  if (rafId) {
    cancelAnimationFrame(rafId);
    rafId = 0;
  }
}

// ?debug shows the script and bullet counters over the game.
const debugEl = location.search.includes('debug')
  ? document.body.appendChild(Object.assign(document.createElement('pre'), { id: 'debug' }))
  : null;

// Keep the Rust panic text, so a crash can be reported without opening F12.
let lastPanic = '';
const consoleError = console.error.bind(console);
console.error = (...args) => {
  if (String(args[0]).includes('panicked')) lastPanic = String(args[0]);
  consoleError(...args);
};

function gameFrame(now) {
  if (!gameRunning) return;
  accumulator += Math.min(now - lastFrameTime, 100);
  lastFrameTime = now;
  // TH10 logic is locked to 60 FPS: skip extra refreshes on 120/144 Hz screens.
  if (accumulator < FRAME_MS - 1) {
    rafId = requestAnimationFrame(gameFrame);
    return;
  }
  accumulator = Math.min(accumulator - FRAME_MS, FRAME_MS);
  const tickStart = performance.now();
  let status;
  try {
    status = web_tick(FRAME_MS);
    tickTotal += performance.now() - tickStart;
  } catch (error) {
    console.error(error);
    stopGameLoop();
    const log = safeErrorLog();
    setStatus(`Ошибка игрового цикла: ${error}\n${lastPanic}${log ? `\n${log}` : ''}`, 'error');
    return;
  }

  if (status.startsWith('running')) {
    frameCounter += 1;
    if (frameCounter % 30 === 0) {
      // ?fps in the address shows the frame time in the tab title.
      if (location.search.includes('fps')) document.title = `${(tickTotal / 30).toFixed(1)} мс`;
      tickTotal = 0;
      if (debugEl) debugEl.textContent = web_diag();
    }
    rafId = requestAnimationFrame(gameFrame);
  } else if (status === 'closed') {
    stopGameLoop();
    setStatus('Игра завершена.', 'ok');
  } else {
    stopGameLoop();
    const log = safeErrorLog();
    setStatus(`Ошибка игры: ${status}${log ? `\n${log}` : ''}`, 'error');
  }
}

function safeErrorLog() {
  try {
    const text = web_error_log();
    if (!text) return '';
    return text.length > 1200 ? `${text.slice(0, 1200)}…` : text;
  } catch (error) {
    console.error(error);
    return '';
  }
}

function startGame() {
  if (gameRunning) return;
  let startStatus;
  try {
    startStatus = web_start();
  } catch (error) {
    console.error(error);
    const log = safeErrorLog();
    setStatus(`Не удалось запустить игру: ${error}${log ? `\n${log}` : ''}`, 'error');
    return;
  }
  if (startStatus.startsWith('ok')) {
    gameRunning = true;
    document.body.classList.add('playing');
    frameCounter = 0;
    lastFrameTime = performance.now();
    setStatus(startStatus, 'ok');
    rafId = requestAnimationFrame(gameFrame);
  } else if (startStatus === 'closed') {
    setStatus('Игра завершена.', 'ok');
  } else {
    const log = safeErrorLog();
    setStatus(`Не удалось запустить игру: ${startStatus}${log ? `\n${log}` : ''}`, 'error');
  }
}

let bgmLoadPromise = null;

async function tryLoadBgmFile() {
  if (bgmLoadPromise) return bgmLoadPromise;
  bgmLoadPromise = (async () => {
    const candidates = ['thbgm.dat', './thbgm.dat', '../data/thbgm.dat', 'data/thbgm.dat'];
    for (const url of candidates) {
      let response;
      try {
        response = await fetch(url, { cache: 'no-store' });
      } catch (error) {
        continue;
      }
      if (!response.ok) continue;
      let buffer;
      try {
        buffer = await response.arrayBuffer();
      } catch (error) {
        continue;
      }
      if (!buffer || buffer.byteLength === 0) continue;
      const bytes = new Uint8Array(buffer);
      if (globalThis.th10Platform && globalThis.th10Platform.registerStreamFile) {
        globalThis.th10Platform.registerStreamFile('thbgm.dat', bytes);
        web_register_stream_file('thbgm.dat', bytes.length);
        return true;
      }
    }
    return false;
  })();
  return bgmLoadPromise;
}

async function loadArchiveFile(file) {
  setStatus(`Чтение ${file.name}…`);
  const buffer = await file.arrayBuffer();
  const bytes = new Uint8Array(buffer);
  // Register th10.dat in the VFS (web_register_file normalizes the path).
  web_register_file('th10.dat', bytes);
  if (!web_load_main_archive('th10.dat')) {
    setStatus(
      `Не удалось разобрать архив "${file.name}" (${bytes.length} байт). Нужна оригинальная версия TH10 v1.00a.`,
      'error',
    );
    return;
  }
  setStatus('Загрузка музыки…');
  await tryLoadBgmFile();
  setStatus('Архив загружен и разобран.', 'ok');
  startGame();
}

async function tryAutoLoadArchive() {
  const candidates = ['th10.dat', './th10.dat', '../data/th10.dat', 'data/th10.dat'];
  for (const url of candidates) {
    let response;
    try {
      response = await fetch(url, { cache: 'no-store' });
    } catch (error) {
      continue;
    }
    if (!response.ok) continue;
    let buffer;
    try {
      buffer = await response.arrayBuffer();
    } catch (error) {
      continue;
    }
    if (!buffer || buffer.byteLength === 0) continue;
    const bytes = new Uint8Array(buffer);
    web_load_archive_bytes(bytes);
    if (web_load_main_archive('th10.dat')) {
      setStatus(`Архив ${url} загружен, загрузка музыки…`, 'ok');
      await tryLoadBgmFile();
      setStatus(`Архив ${url} загружен и разобран.`, 'ok');
      startGame();
      return true;
    }
  }
  return false;
}

// ---------------------------------------------------------------------------
// Input / audio bridges
// ---------------------------------------------------------------------------

const codeToVk = {
  KeyZ: 0x5a,
  KeyX: 0x58,
  KeyR: 0x52,
  KeyD: 0x44,
  KeyP: 0x50,
  KeyS: 0x53,
  KeyQ: 0x51,
  Home: 0x24,
  Enter: 0x0d,
  NumpadEnter: 0x0d,
  ShiftLeft: 0x10,
  ShiftRight: 0x10,
  ControlLeft: 0x11,
  ControlRight: 0x11,
  Escape: 0x1b,
  ArrowUp: 0x26,
  ArrowDown: 0x28,
  ArrowLeft: 0x25,
  ArrowRight: 0x27,
  Numpad8: 0x68,
  Numpad2: 0x62,
  Numpad4: 0x64,
  Numpad6: 0x66,
  Numpad9: 0x69,
  Numpad7: 0x67,
  Numpad1: 0x61,
  Numpad3: 0x63,
};

function eventToVk(event) {
  if (event.code && codeToVk[event.code] !== undefined) {
    return codeToVk[event.code];
  }
  if (event.key && event.key.length === 1) {
    const code = event.key.toUpperCase().charCodeAt(0);
    if (code >= 0x30 && code <= 0x5a) return code;
  }
  return event.keyCode || 0;
}

function installKeyboardBridge() {
  const isTextInput = (event) =>
    event.target && (event.target.tagName === 'INPUT' || event.target.tagName === 'TEXTAREA');
  window.addEventListener('keydown', (event) => {
    if (isTextInput(event)) return;
    const vk = eventToVk(event);
    if (vk !== 0) {
      web_set_key_state(vk, true);
      if (event.code && (event.code.startsWith('Arrow') || event.code === 'Space')) {
        event.preventDefault();
      }
    }
  });
  window.addEventListener('keyup', (event) => {
    if (isTextInput(event)) return;
    const vk = eventToVk(event);
    if (vk !== 0) {
      web_set_key_state(vk, false);
      if (event.code && (event.code.startsWith('Arrow') || event.code === 'Space')) {
        event.preventDefault();
      }
    }
  });
  window.addEventListener('blur', () => {
    web_clear_keyboard_state();
  });
}

// The audio layer (www/th10Audio.js, owned by the audio agent) exposes
// th10Audio.resume(); browsers only allow audio after a user gesture.
function installAudioResume() {
  const resume = () => {
    if (window.th10Audio && typeof window.th10Audio.resume === 'function') {
      try {
        const result = window.th10Audio.resume();
        if (result && typeof result.catch === 'function') result.catch(() => {});
      } catch (error) {
        console.warn('th10Audio.resume failed', error);
      }
    }
  };
  window.addEventListener('pointerdown', resume);
  window.addEventListener('keydown', resume);
  window.addEventListener('touchstart', resume, { passive: true });
}

async function main() {
  try {
    await init();
    installKeyboardBridge();
    installAudioResume();
    setStatus(`${web_init()} (VFS: ${web_vfs_list_files().split('\n').filter(Boolean).length} файлов)`);
  } catch (error) {
    console.error(error);
    setStatus(`Ошибка инициализации wasm: ${error}`, 'error');
    return;
  }

  archiveFileEl.addEventListener('change', async () => {
    const file = archiveFileEl.files && archiveFileEl.files[0];
    if (!file) return;
    try {
      stopGameLoop();
      await loadArchiveFile(file);
    } catch (error) {
      console.error(error);
      setStatus(`Ошибка загрузки: ${error}`, 'error');
    }
  });

  const autoLoaded = await tryAutoLoadArchive();
  if (!autoLoaded) {
    setStatus(
      'Выберите th10.dat вручную или положите его рядом со страницей (fetch th10.dat).',
    );
  }
}

main();
