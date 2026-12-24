import init, {
  web_init,
  web_register_file,
  web_load_archive_bytes,
  web_load_main_archive,
  web_list_archive_entries,
  web_read_archive_entry,
  web_vfs_list_files,
  web_set_key_state,
  web_clear_keyboard_state,
  web_start,
  web_tick,
  web_error_log,
} from './pkg/th10_web.js';

const statusEl = document.getElementById('status');
const archiveFileEl = document.getElementById('archive-file');
const archivePanelEl = document.getElementById('archive-panel');
const archiveSummaryEl = document.getElementById('archive-summary');
const entriesBodyEl = document.getElementById('entries-body');
const entryNameEl = document.getElementById('entry-name');
const readEntryEl = document.getElementById('read-entry');
const entryPreviewEl = document.getElementById('entry-preview');

function setStatus(text, kind = '') {
  statusEl.textContent = text;
  statusEl.className = `status ${kind}`;
}

function formatBytes(count) {
  if (count < 1024) return `${count} Б`;
  if (count < 1024 * 1024) return `${(count / 1024).toFixed(1)} КБ`;
  return `${(count / (1024 * 1024)).toFixed(2)} МБ`;
}

function renderEntries(text) {
  entriesBodyEl.textContent = '';
  const lines = text.split('\n').filter((line) => line.length > 0);
  for (const line of lines) {
    const [name, sizeText] = line.split('\t');
    const size = Number(sizeText || '0');
    const row = document.createElement('tr');
    const nameCell = document.createElement('td');
    nameCell.textContent = name;
    const sizeCell = document.createElement('td');
    sizeCell.textContent = `${size} (${formatBytes(size)})`;
    row.appendChild(nameCell);
    row.appendChild(sizeCell);
    row.addEventListener('click', () => {
      entryNameEl.value = name;
      readSelectedEntry();
    });
    entriesBodyEl.appendChild(row);
  }
  return lines.length;
}

function readSelectedEntry() {
  const name = entryNameEl.value.trim();
  if (!name) return;
  const bytes = web_read_archive_entry(name);
  if (!bytes || bytes.length === 0) {
    entryPreviewEl.textContent = `Запись "${name}" не найдена или пуста.`;
    return;
  }
  const limit = Math.min(bytes.length, 256);
  const hex = Array.from(bytes.slice(0, limit))
    .map((b) => b.toString(16).padStart(2, '0'))
    .join(' ');
  entryPreviewEl.textContent = `${name}: ${bytes.length} байт\n\n${hex}${bytes.length > limit ? ' …' : ''}`;
}

// Parse the registered th10.dat and fill the archive inspection panel.
// Returns true when the PBG archive parsed successfully.
function refreshArchiveView(bytes, label) {
  const ok = web_load_main_archive('th10.dat');
  if (!ok) {
    archivePanelEl.classList.add('hidden');
    return false;
  }
  const listText = web_list_archive_entries();
  const count = renderEntries(listText);
  archivePanelEl.classList.remove('hidden');
  archiveSummaryEl.textContent = `Файл: ${label} (${bytes.length} байт), записей: ${count}`;
  if (count > 0) {
    const firstName = listText.split('\n')[0].split('\t')[0];
    entryNameEl.value = firstName;
  }
  return true;
}

// ---------------------------------------------------------------------------
// Non-blocking game loop: one wasm frame per requestAnimationFrame.
// ---------------------------------------------------------------------------

let gameRunning = false;
let rafId = 0;
let lastFrameTime = 0;
let frameCounter = 0;

function stopGameLoop() {
  gameRunning = false;
  if (rafId) {
    cancelAnimationFrame(rafId);
    rafId = 0;
  }
}

function gameFrame(now) {
  if (!gameRunning) return;
  const dt = now - lastFrameTime;
  lastFrameTime = now;
  let status;
  try {
    status = web_tick(dt);
  } catch (error) {
    console.error(error);
    stopGameLoop();
    const log = safeErrorLog();
    setStatus(`Ошибка игрового цикла: ${error}${log ? `\n${log}` : ''}`, 'error');
    return;
  }

  if (status.startsWith('running')) {
    frameCounter += 1;
    if (frameCounter % 30 === 0) {
      setStatus(status);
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

async function loadArchiveFile(file) {
  setStatus(`Чтение ${file.name}…`);
  const buffer = await file.arrayBuffer();
  const bytes = new Uint8Array(buffer);
  // Register th10.dat in the VFS (web_register_file normalizes the path).
  web_register_file('th10.dat', bytes);
  if (!refreshArchiveView(bytes, file.name)) {
    setStatus(
      `Не удалось разобрать архив "${file.name}" (${bytes.length} байт). Нужна оригинальная версия TH10 v1.00a.`,
      'error',
    );
    return;
  }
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
    if (refreshArchiveView(bytes, url)) {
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

  readEntryEl.addEventListener('click', readSelectedEntry);

  const autoLoaded = await tryAutoLoadArchive();
  if (!autoLoaded) {
    setStatus(
      'Выберите th10.dat вручную или положите его рядом со страницей (fetch th10.dat).',
    );
  }
}

main();
