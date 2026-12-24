import init, {
  web_init,
  web_register_file,
  web_load_main_archive,
  web_list_archive_entries,
  web_read_archive_entry,
  web_vfs_list_files,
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

async function loadArchiveFile(file) {
  const buffer = await file.arrayBuffer();
  const bytes = new Uint8Array(buffer);
  web_register_file('th10.dat', bytes);
  const ok = web_load_main_archive('th10.dat');
  if (!ok) {
    setStatus(
      `Не удалось разобрать архив "${file.name}" (${bytes.length} байт). Нужна оригинальная версия TH10 v1.00a.`,
      'error',
    );
    archivePanelEl.classList.add('hidden');
    return;
  }
  const listText = web_list_archive_entries();
  const count = renderEntries(listText);
  archivePanelEl.classList.remove('hidden');
  archiveSummaryEl.textContent = `Файл: ${file.name} (${bytes.length} байт), записей: ${count}`;
  setStatus('Архив загружен и разобран.', 'ok');
  if (count > 0) {
    const firstName = listText.split('\n')[0].split('\t')[0];
    entryNameEl.value = firstName;
  }
}

async function main() {
  try {
    await init();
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
      setStatus(`Чтение ${file.name}…`);
      await loadArchiveFile(file);
    } catch (error) {
      console.error(error);
      setStatus(`Ошибка загрузки: ${error}`, 'error');
    }
  });

  readEntryEl.addEventListener('click', readSelectedEntry);
}

main();
