# TH10 → Rust/Web — единый рабочий документ

Это единственный рабочий документ проекта. Здесь цель, правила порта, архитектура,
статус, очередь работ и инструкции для sub-агентов. Обновлять при каждом важном шаге.

## Цель и границы

- Исходник: `D:\opencode\th10\th10-main` (реконструкция TH10 v1.00a на C++).
  Читаем его только как эталон поведения и имён. Ничего в исходнике не меняем.
- Результат: Rust-порт для браузера (WebAssembly) в этом каталоге
  `D:\opencode\th10\th10-web`.
- Игровые данные (включая `th10.dat`) в репозиторий не коммитим. Пользователь
  подгружает свою легальную копию в браузере или кладёт рядом с `web/www` в
  `data/` (см. ниже).
- Сборка только в GitHub Actions. На локальный компьютер ничего не ставим:
  ни Rust, ни Node, ни wasm-pack. Локальные Python/Git допустимы для мелких
  вспомогательных операций, но не для сборки.

## Каталоги

```
th10-web/
  PORTING.md                 этот документ
  .github/workflows/build.yml сборка/тест/артефакт в GitHub Actions
  .opencode/agents/*.md      sub-агенты-переписчики
  web/                       ВЕСЬ наш веб-код
    Cargo.toml               Rust crate (cdylib для wasm)
    src/*.rs                 порт C++ файлов + наши web-слои
    www/index.html, app.js   загрузочная страница
    www/th10Platform.js      JS-мост (время, лог, VFS-события)
    www/pkg/                 результат wasm-pack (генерируется в CI, не коммитить)
```

## Правила порта (обязательны для всех агентов)

1. **Имена сохраняем.** `Foo.cpp` + `Foo.hpp` (и `Foo.inl`) → один `web/src/Foo.rs`.
   Одиночный `Bar.cpp` или `Bar.hpp` → `web/src/Bar.rs` с тем же базовым именем.
   Имена типов, полей, функций, глобальных переменных сохраняем как в C++.
   Crate-wide разрешены `non_snake_case`, `non_upper_case_globals`,
   `non_camel_case_types` — это нормально.
2. **Пространства имён C++** (`th10::`, `ReplayFile::`, `FileSystem::`) в Rust
   раскладываем так: либо `impl`/модуль с тем же именем, либо функции верхнего
   уровня файла (например `Lzss::AddString` → `crate::Lzss::AddString`).
   Имя сущности при этом не меняем. Статические методы класса, ставшие
   функциями модуля, вызываются как `crate::Lzss::InitTree(...)`.
3. **Типы:** `int` → `i32`, `unsigned int`/`DWORD` → `u32`, `short` → `i16`,
   `unsigned short` → `u16`, `unsigned char`/`BYTE`/`u8` → `u8`,
   `signed char` → `i8`, `float` → `f32`, `double` → `f64`, `bool` → `bool`.
   Размерные typedef-проверки `typedef char ...[(...)?1:-1]` и `offsetof`
   не переносим: для web-порта важна логика, а не побайтовый layout x86.
   Порядок и имена полей структур сохраняем; `#[repr(C)]` ставим там, где это
   помогает соответствию или сериализации.
4. **Win32/DirectX не тащим в игровые модули.** Все вызовы ОС/графики идут через
   `Platform.rs` (VFS, файлы, критические секции, время, лог, ресурсы) и через
   будущие `Renderer.rs`/`Audio.rs`. Если файл использует Win32 API, сначала
   добавь нужный shim в `Platform.rs`, затем переводи файл.
5. **Память:** вместо `malloc/free` и сырых указателей — `Vec`, `Option`,
   индексы/`Box`. Глобальные буферы/массивы допускаются как `static mut` с
   `unsafe` (crate уже разрешает `static_mut_refs`), но без ссылок, живущих
   через вызовы с рекурсией/перезаписью. Никаких `transmute` сырых байтов
   без необходимости.
6. **Строки:** пути и ASCII-имена — `&str`/`String`. Тексты игры в Shift-JIS
   и бинарные данные — байты (`Vec<u8>`/`&[u8]`); не портим кодировку
   преобразованием в UTF-8 «наугад».
7. **Вариативные функции** (`Log(fmt, ...)`, `AddSmallFormatText`) в Rust
   получают готовую строку/аргументы (`&str`, `format!(...)`), имя метода
   сохраняем. Возврат указателя на строку-формат можно не сохранять, если
   вызывающие его игнорируют.
8. **Биты и переполнения** (`u32`/`u16` wrap, `static_cast` и т.п.) повторяем
   осознанно: `wrapping_add/sub/mul`, `as`. Не меняем логику на «более
   красивую», если в комментарии исходника сказано, что особенность важна для
   поведения (например repeat-flags, Decrypt/Encrypt, LZSS).
9. **Один файл = один модуль.** После создания `web/src/Foo.rs` обязательно
   добавить `pub mod Foo;` в `web/src/lib.rs` (если модуль ещё не подключён).
10. **Не коммитить** `web/target/`, `web/www/pkg/`, бинарники игры, `th10.dat`.
11. Каждый агент после работы обновляет раздел «Статус» в этом файле (кратко:
    какие файлы готовы, что осталось/заблокировано) и сообщает результат
    родителю. Не переписывай чужие файлы без необходимости.

## Архитектура web-версии

- `web/` — Rust-крейт `th10-web`, собирается в wasm (`wasm-bindgen`,
  `--target web`). Crate-type: `cdylib` + `rlib` (чтобы `cargo test` шёл нативно).
- `Platform.rs` — наш слой совместимости:
  - виртуальная файловая система `VFS` (`HashMap` имя→байты), которую JS
    наполняет через `web_register_file` / `web_register_resource`;
  - Win32-совместимые shim'ы (`CreateFileA`, `ReadFile`, `WriteFile`,
    `CloseHandle`, `SetFilePointer`, `GetFileSize`, `DeleteFileA`,
    `GetModuleFileNameA`, `FormatMessageA`, `GetLastError`);
  - заглушки критических секций (wasm однопоточный), время, лог, message box.
- `PbgArchive.rs` читает `th10.dat` (PBG-архив) из VFS; `FileSystem.rs` —
  доступ к архиву/диску, шифрование replay/конфигов.
- `WebBridge.rs` — тонкие `#[wasm_bindgen]` экспортные функции для JS.
  Это единственное место, где живут wasm-экспорты. Игровые модули его не знают.
- Рендер: D3D9-вызовы из `AnmManager`/`D3d9View`/`StageDraw` будут заменены
  на `Renderer.rs` (WebGL2 через JS-мост или `web-sys`, решим при порте ANM).
  Пока рисуем/логируем через JS.
- Звук: `Sound`/`Midi` → `Audio.rs` на WebAudio (позже).
- Ввод: `Input*` → `Platform.rs` + JS-события клавиатуры/геймпада.
- Потоки/воркеры (`ScriptViewerWorker`, поток загрузки) в wasm однопоточные:
  эмулируем состоянием/очередью, без `std::thread`.
- Игровой цикл: JS `requestAnimationFrame` вызывает экспорт `web_tick(dt)` (когда
  появится Main/Loop); сейчас JS просто загружает архив и показывает содержимое.

### Загрузка данных

`web/www/app.js`:
1. Пользователь выбирает файл `th10.dat` (input type=file) — байты читаются в
   `Uint8Array`, вызывается `web_register_file("th10.dat", bytes)`.
2. Вызывается `web_load_main_archive("th10.dat")` — Rust парсит PBG-архив.
3. Показывается число записей/размеры (`web_list_archive_entries()`), можно
   прочитать запись (`web_read_archive_entry(name)`).

Позже сюда добавится загрузка отдельных ресурсов (`th10.exe`-ресурсы, шрифты,
bgm) через `web_register_resource`/VFS.

## Проверка Rust через онлайн-компилятор (без локального Rust)

`check_rust_online.py` собирает ВСЕ модули `web/src` в один файл-бандл
(исключая `WebBridge.rs` и вырезая `use wasm_bindgen` из `Platform.rs` — у
онлайн-компилятора нет внешних крейтов), отправляет бандл одним POST-запросом
в Godbolt API (rustc stable) и печатает диагностику компилятора:

```sh
python check_rust_online.py            # проверка библиотеки
python check_rust_online.py --test     # библиотека + #[cfg(test)] код
```

Выход `exit=0` — код компилируется. Это основная проверка для агентов-переводчиков:
после портирования запускай её, чини ошибки ТОЛЬКО в своих файлах и добейся
`exit=0` (ошибки чужих параллельных файлов — не трогай, упомяни в отчёте).
`WebBridge.rs` и wasm-специфичные части `Platform.rs` этой проверкой не
покрываются (их проверяет только GitHub Actions).

## Сборка (GitHub Actions)

`.github/workflows/build.yml`:
- job `check-and-test`: `cargo check` нативно, `cargo test` нативно,
  `cargo check --target wasm32-unknown-unknown`.
- job `build-web`: `wasm-pack build --release --target web --out-dir www/pkg`
  из каталога `web/`, загрузка артефакта `th10-web` (каталог `web/www`) через
  `actions/upload-artifact@v4`.

Локально ничего не устанавливаем. Чтобы посмотреть результат: скачать артефакт
`th10-web` из Actions, распаковать и из каталога `web/www` запустить
`python -m http.server 8080` (Python уже есть), открыть `http://localhost:8080`.
Для публикации на GitHub Pages позже можно добавить deploy-job (сейчас не
включён, чтобы не требовать настройки Pages).

## Sub-агенты

Определения лежат в `.opencode/agents/`. Запускать через `subagent` с
подходящим агентом и конкретным заданием (список файлов + что именно сделать):

- `porter-core` — ядро/платформа: `Platform`, файлы, архивы, сжатие, RNG,
  конфигурация, ввод, Main/Startup/GameManager, звук/рендер-платформа.
- `porter-anm` — ANM-движок, рендер-структуры, шейпы/скрипты ANM, текст,
  переходы, StageDraw/StageScript.
- `porter-gameplay` — ECL VM, Enemy*, Bullet*, Laser*, Player*, Item*,
  Chain, SpellPanel, статистика.
- `porter-ui` — FrontEnd*, Gui*, Hint*, ScriptViewer*, ResultMenu*, Ending,
  SptTest, VmIdInterrupt.
- `porter-audit` — проверка уже переведённых файлов на компилируемость
  (типы, заимствования, `static mut`, отсутствующие импорты) без компилятора,
  правки только по согласованию/мелкие исправления.

Правило для sub-агента: сначала прочитать `PORTING.md`, затем исходные
`.cpp`/`.hpp` из `D:\opencode\th10\th10-main\src`, затем писать `.rs` в
`web/src`. Не добавлять зависимости без нужды; не трогать игровые данные.

## Текущий статус

### Готово (батч 1 — каркас + фундамент)

- Каркас проекта, `PORTING.md`, workflow, web-оболочка (`web/www`), sub-агенты.
- `Platform.rs` — VFS, Win32 file shims, время/лог, ресурсы, критические секции.
- `Decompress.rs` — `DecompressData`, `g_DecompressionRing`.
- `Lzss.rs` — `CompressData`, `Lzss` tree-функции, `g_LzssTree`.
- `PbgFile.rs` — `IPbgFile`, `CPbgFile`, режимы.
- `ResFile.rs` — `CMemoryPbgFile`, `CWin32ResourcePbgFile`.
- `PbgArchive.rs` — `PbgArchive` (Load, ParseHeader, AllocEntries,
  ReadDecompressEntry, FindEntry, Release), профили расшифровки,
  глобальные `g_PbgArchives[20]`, `g_MainPbgArchive`, `g_PbgArchiveCount`.
- `ArchiveOrDiskPath.rs` — выбор архива/диска, чтение/размер.
- `FileSystem.rs` — `FileSystem::*` (OpenFile, CheckIfFileAlreadyExists,
  WriteFile, LoadArchive, Decrypt, Encrypt, OpenWriteFile, WriteToOpenFile,
  CloseWriteFile), `ReplayFile::*`.
- `Rng.rs`, `RandomMath.rs`, `RandomAdvance.rs` — RNG и глобальные `g_RngView`,
  `g_AlternateRngView`.
- `InputState.rs` — `FrontEndInputView`, `UpdateDebugRepeat`, `IsActiveInline`;
  `IsRepeated` будет добавлен в `FrontEnd.rs` (там его исходное определение).
- `GameConfiguration.rs` — `GameConfigurationView` + `ResetDefaults`
  (тело из `GameManagerLifecycle.cpp` перенесено сюда осознанно, чтобы не
  тащить весь lifecycle; при порте `GameManagerLifecycle.rs` не дублировать).
- `GameErrorContext.rs` — `GameErrorContext` (Log/Fatal/Flush/ResetBuffer).
- `WebBridge.rs` — экспорт `web_init`, `web_register_file`,
  `web_register_resource`, `web_load_main_archive`, `web_list_archive_entries`,
  `web_read_archive_entry`, `web_vfs_list_files`, `web_set_key_state`,
  `web_clear_keyboard_state`.
- `web/www/index.html`, `app.js`, `th10Platform.js`, `style.css`.
- Rust-тесты: LZSS compress/decompress round-trip, RNG, конфиг,
  decrypt/encrypt round-trip (в файлах модулей).

### Готово (батч 2 — core: платформенные shim'ы и ввод, частично)

- `FileSystemPathSuffix.rs` — `ArchiveEntrySuffix`.
- `LegacyWindowsVersion.rs` — `DetectLegacyWindowsVersion`; в `Platform.rs`
  добавлены `OSVERSIONINFOA`/`GetVersionExA` (web: NT 10.0, platform 2).
- `ProcessLaunch.rs` — `LaunchProcessWithOptionalWait`; в `Platform.rs` —
  `STARTUPINFOA`/`PROCESS_INFORMATION`/`CreateProcessA`/`GetExitCodeProcess`
  (на web возвращают ошибку, процесс не запускается).
- `GameKeyboardReset.rs` — `ClearKeyboardHighBits`; в `Platform.rs` — буфер
  клавиатуры (`GetKeyboardState`/`SetKeyboardState`/`set_key_state`), в
  `WebBridge.rs` — экспорт `web_set_key_state`/`web_clear_keyboard_state`.
- `InputPolling.rs`, `InputKeyboardSnapshot.rs`,
  `InputWinmmJoystickCapabilities.rs` — `InputBindingSetView` (массив
  привязок + синхронизация binding 0 с `g_FrontEndInput`), `PollInputFrame`,
  `MergeJoystickInput`, `FrontEndGetControllerState`,
  `InputKeyboardSnapshotView::ReadKeyboardState`,
  `InputReadWinmmJoystickCapabilities`; в `Platform.rs` — заглушки
  `joyGetPosEx`/`joyGetDevCapsA` (WinMM-джойстик в браузере не найден).
- Rust-тесты для `ArchiveEntrySuffix`, `DetectLegacyWindowsVersion`,
  `LaunchProcessWithOptionalWait`, `ClearKeyboardHighBits`, `PollInputFrame`
  (пустой ввод, pressed/released/repeat, синхронизация с `g_FrontEndInput`)
  и `ReadKeyboardState`.
- `web/www/app.js`: `keydown`/`keyup`/`blur` → `web_set_key_state`/
  `web_clear_keyboard_state` с маппингом `KeyboardEvent.code`/keyCode в VK-коды
  (клавиатурный ввод в браузере подключён).

### Готово частично (батч 2b — дополнительные типы/заголовки core)

- `InputDirectInputDeviceEnum.rs` — callback перечисления DirectInput-падов
  (`g_InputDirectInput8` пока нулевой placeholder из ProductData).
- `InputDirectInputRange.rs` — callback диапазонов осей
  (`InputAxisRangePropertyView`, `InputEnumAxisRangeCallback`).
- `GameScoreState.rs` — `GameScoreTimerView`, `GameScoreStateView`,
  `GameStartupStateView` и глобалы (методы поведения — в следующих батчах).
- `GameStageDescriptor.rs` — `GameStageUpdateView` + `g_GameStageUpdate`.
- `GameStartupVersion.rs` — `GameLoadStartupVersion` + строки/глобалы версии.
- `GuiScore.rs` — `GuiScoreView::Add` + `g_GuiScore`.
- `ReplayTimingSource.rs` — `ReplayTimingSource` + `g_ReplayTimingSource`.
- `SoundFormat.rs` — `ThBgmFormat`/`WAVEFORMATEX`.
- `EnemySoundQueue.rs` — структура `EnemySoundQueueView` (методы очереди ещё
  не портированы).

### Готово частично (батч 3 — ANM: заголовки/типы, без .cpp)

- `D3d9View.rs` — все view-структуры/typedef/константы из `D3d9View.hpp`
  (`D3d9DeviceVtableView`, `D3d9VertexBufferVtableView`,
  `D3d9TextureVtableView`, `D3d9SurfaceVtableView`, `D3d9ClearRectView`,
  `D3d9ViewConstants` → assoc consts + unqualified `D3D9_VIEW_*`), реальных
  вызовов D3D нет; vtable-метод `D3d9DeviceView::SetTexture` — через
  `Option<extern "system" fn>`.
- `AnmManager.rs` — все типы/enum/константы/структуры из `AnmManager.hpp`
  (`AnmFloat3View`/`AnmFloat4View`/`AnmFloat2View`, `AnmColorView`,
  `AnmOpcodeView` + `ANM_OP_*`, `AnmInterpolationModeView` + константы,
  wire-layout операнды, `AnmRawInstructionView`, `AnmInt3View`,
  `AnmVmTimerView`, интерполяции, `AnmMatrixView`, `AnmVmLayerNodeView`,
  `AnmVmView`, `AnmSpriteView`/`AnmLoadedView`/`AnmTextureEntryView`,
  `AsciiManagerView`, `AnmRenderManagerView`, `AnmViewportOwnerView`,
  `AnmPhotoBlendView`, `AnmChainElementView`, vertex-views и др.), inline-тела
  (`AnmVmView::Initialize` из `AnmVmInitialize.inl`, `Tick`/`SetCurrent`/
  `Decrement`, операторы/конструкторы, `AddVmToPrimaryBack`, accessor'ы),
  глобалы как `static mut` с нулевой/пустой
  инициализацией (реальные владельцы — `AnmManager.cpp`/ProductData).
  Битовые поля `flags35C` заменены на `u32` + accessor-методы
  (`visible()`, `set_visible()` и т.п.); анонимные union-алиасы цвет/uv
  и вершин — методами.
- `AnmVmId.rs` — `AnmVmIdView` + `Uninitialized`, конструкторы, `PartialEq`/
  `operator_eq`, wrapping `post_increment` (постфикс), inline
  `MarkForDeletionAndClear`; позже добавлены методы из `AnmVmId.cpp`
  (`GetVm`, `SetInterrupt`, `SetFlag2`, `ClearFlag2`, `Release`, `SetSprite`,
  `SetSpriteWithAnm`).
- Unit-тесты: арифметика `AnmFloat3View`/`AnmFloat2View`, `AnmInt3View`
  (порядок слотов x,z,y и wrapping), `AnmColorView`, маска аргументов,
  `AnmVmTimerView`, `AnmRawInstructionView` layout/cursor, размеры и offset'ы
  ключевых структур (включая 32-битные под `cfg(target_pointer_width="32")`),
  `AnmVmIdView` wrapping increment.

### Готово частично (батч 4 — Main/Worker, ANM .cpp-слой, заголовки геймплея)

- `Main.rs` — типы/enum/структуры из `Main.hpp`, inline `MainSupervisorView::SetFogEnabled`,
  глобалы-placeholder'ы; из `Main.cpp` тела методов ещё не портированы.
- `MainDebugRecords.rs` — `MainSupervisorView::MatchDebugRecord`.
- `ScriptViewerWorker.rs` — `ScriptViewerWorkerView` + конструктор; `Stop/Start` из `.cpp` позже.
- `AnmManager.rs` — реализованы `AnmVmTimerView::Initialize/Add`,
  `AnmMatrixView::SetIdentity`, `AnmVmLayerNodeView::InsertAfter`,
  `AnmRenderManagerView::FindVm`/`MarkVmForDeletion`; заглушки `todo!()` остались
  для `ExecuteScript`, `AnmLoadedView::SetSprite`, `SetAndExecuteScriptIndex`.
- `AnmLoadedStartScript.rs` — `AnimationResource_0043E710`,
  `LoadScript_0043e710`, `StartAnmLoadedScript`.
- `AnmVmCreate.rs` — `AnmVmFlagValue`, `AnmLoadedView::InitializeVm`.
- `AnmVmStartScript.rs` — `AnmVmStartScript`.
- `EclVm.rs` — типы/enum/структуры из `EclVm.hpp` (без `.cpp`).
- `EnemyGameState.rs` — `SpellPanelIdSlotsView`, `EnemyGameStateView`,
  `EnemyChapterStateView`, inline `InvalidateSpellBonus`, глобалы.
- `EnemyCancel.rs` — view-структуры и `todo!()`-заглушки функций.
- `EnemyPrimaryResources.rs`, `ItemResources.rs`, `ItemPowerDisplay.rs`,
  `GameEffectUpdate.rs` — view-структуры/глобалы (методы позже).
- `EclWorldAnchor.rs` — полностью портированы `.hpp`+`.cpp`
  (`PublishEclWorldAnchor`, offsets 224/16).
- `InputDirectInputDeviceEnum.rs`/`InputDirectInputRange.rs` — callbacks DirectInput
  (без реального DirectInput на web).
- `Platform.rs` — добавлены Win32-типы для `Main.hpp` (`HWND`, `HINSTANCE`,
  `UINT`, `WPARAM`, `LPARAM`, `LRESULT`, `LARGE_INTEGER`), `CRITICAL_SECTION`
  дополнен padding до 24 байт.

### Готово частично (батч 5 — MainConfiguration/GameManager, без SupervisorModes)

- `MainConfiguration.rs` — `MainLoadConfiguration` + все 12 строк лога
  (декодированы из ProductData.asm Shift-JIS → UTF-8); `Fatal` с `%s`
  разворачивается в форматированную строку.
- `GameManager.rs` — структура `GameManager`, `GameChainElementView` (opaque),
  глобал `g_GameManager`, заглушка `GameManagerCleanup` (тело в `GameManager.cpp`).
- `GameManagerLifecycle.rs` — конструктор `GameManager::new` (memset),
  `GameManagerLoadThread`, `MainSupervisorView::StartModeThread`
  (однопоточный web: поля worker'а заполняются, поток не создаётся),
  `GameManagerCreate`; заглушка `GameManagerInitialize` (тело в `GameManager.cpp`).

### Готово (батч 6 — волна из 6 агентов: ANM .cpp-слой, core, enemy, bullet, gui)

Вся кодовая база (84 модуля, ~24.7k строк) проверена онлайн-компилятором:
`python check_rust_online.py --test` → library exit=0, library+tests exit=0.

- `AnmManager.rs` (батч 2): `AnmVariableView` (ANM_VAR_*), `AnmRandomU32InRange`,
  `AddNormalizeAngle`, `CalculateAnmInterpolation`, `GetFloatVar`/`GetIntVar`/
  `GetFloatVarPtr`/`GetIntVarPtr`, `Start*Interpolation`, `FromAngleMagnitude`,
  `ResetTimer`/`Evaluate` всех 4 интерполяций, `SetVmPendingInterrupt(+Execute)`,
  `SetVmPosition`/`SetVmWorldPosition`/`GetVmPosition`, `MarkLoadedVmsForDeletion`,
  `AllocateVm`, `AddVmVariant0-3`, `UpdatePrimaryVms`/`UpdateSecondaryVms`,
  `RemoveVm`, реальные `SetSprite`/`SetAndExecuteScriptIndex` + новый
  `SetAndExecuteScriptIdx`, `AnmSetVmScriptIndexAndExecute`,
  `PlayerMarkManagedVmPending(+WithManager)`. Осталась `todo!()` только
  `ExecuteScript` (интерпретатор ANM).
- `SupervisorModes.rs` — `GameManagerDelete`, `FrontEndDelete`, `LeaveLock`,
  `UpdateGameMode`, `OnUpdate`, `MainRegisterChain`, `GameScoreStateView::SelectNextStage`
  (часть вызовов — локальные `todo!()`-заглушки FrontEnd/Ending/Sound).
- `MainViewport.rs` — `MainConfigureCamera` (нативные D3DX LH-матрицы),
  `MainConfigureGameplayViewport`, `StageDisableSupervisorFog`.
- `MainLifecycle.rs` — `MainSupervisorView::new` (memset + flags 0x140),
  `ReleaseModeOwners`, `ReleaseGame` (часть вызовов — заглушки).
- `StartupNullableDelete.rs` — `StartupNullableDelete`.
- `Startup.rs` — `StartupWorkerViewFull`, `StartupThread`, `RegisterTasks`,
  `OnUpdate`/`OnDraw`/`Draw`, `CreateStartupWorker`, `ReleaseStartupResources`.
- `GameStartupRuntime.rs` — `GameInitializeRuntimeSystems` + заглушки
  `CreateFpsCounter`/`StageResetPublishedCameras`/`SoundDataLoaderThread`.
- `InputDirectInputInit.rs` — `InputDeviceOwnerView`, `InputInitializeDevices`
  (DirectInput8Create — заглушка ошибки), `InputDeviceInitThread` (флаги).
- `ReplayManager.rs` — типы `ReplayManager.hpp`; `ReplayChain.rs` — типы
  `ReplayChain.hpp`; `ReplayHeaderStamp.rs` — `StampReplayHeaderTimeAndCompletion`.
- `Enemy.rs` — все типы/структуры/inline `Enemy.hpp` (1503 строки);
  `EnemyMotion.rs`, `EnemyCallback.rs` (полностью), `VmIdInterrupt.rs`
  (`EnemyMarkPendingInterrupt`), `EnemyGameStateLifecycle.rs`
  (`new`/`RegisterTasks`/`Drop`/`CreateEnemyGameState`).
- `BulletTransform.rs` (`.hpp`+`.cpp`), `BulletManager.rs` (`.hpp`+тела `.cpp`),
  `BulletPoolCreation.rs`, `BulletRuntime.rs`, `BulletDraw.rs`,
  `BulletLifecycle.rs`, `BulletCancelArea.rs`.
- `Gui.rs`, `GuiDraw.rs`, `GuiMessage.rs`, `GuiMessageLeaves.rs`,
  `GuiScoreDisplay.rs`, `GuiSpellNotice.rs`; `Hint.rs` (`.hpp`+часть `.cpp`),
  `HintLoad.rs` (полностью); `SptTest.rs` (`.hpp`+`.cpp`).

### Консолидация после батча 6 (выполнена, checkpoint 0bac3e9)

Дубли статических глобалов и типов сведены к единым владельцам (повторный
скан подтверждает отсутствие дублей):
- `g_EnemyBulletManager`, `BulletManagerView`, `BulletRuntimeView`,
  `Player`, `PlayerFloat3`, `g_Player` → владелец `BulletManager.rs`
  (`Gui.rs`/`Enemy.rs` реэкспортируют).
- `g_ReplayManager`, `ReplayManager`, `ReplayManagerMode`,
  `REPLAY_MANAGER_*` → `ReplayManager.rs` (`Gui.rs`, `MainLifecycle.rs`
  реэкспортируют).
- `StartupWorkerView` (переименован из `StartupWorkerViewFull`), `g_StartupWorker`,
  `CreateStartupWorker` → `Startup.rs` (`Main.rs`/`MainLifecycle.rs`/
  `SupervisorModes.rs` используют единый тип/глобал).
- `GameStatisticsOwner`, `g_GameStatisticsRows` → `Gui.rs` (реэкспорт из `Startup.rs`).
- `g_GameStartupMode` → `ReplayHeaderStamp.rs` (реэкспорт из `Gui.rs`).
- `EnemyMotionView`/`EnemyRuntimeView`/`EnemyFullObjectView`/`EnemyListNodeView`/
  `EnemyManagerView` → `Enemy.rs` (реэкспорт из `Gui.rs`; `GuiMessage.rs`
  использует реальное поле `effectResources`).
- `EnemyEclHostBaseView` → `Enemy.rs` (реэкспорт из `SptTest.rs`).

Остаются заглушки-трейты `FlushVertexBuffer`/`SetupVertexBuffer`/`PreloadAnm`/
`ReleaseAnm`/`CreateVmAtScreenVariant0` (в `Main.rs`, `MainViewport.rs`,
`SupervisorModes.rs`, `Startup.rs`, `GameStartupRuntime.rs`) — заменить
настоящими методами при порте загрузчика/рендера ANM.

### Готово (батч 7 — AnmManager.cpp: ExecuteScript и CreateVm*)

- `AnmManager.rs`: полный порт `AnmRenderManagerView::ExecuteScript`
  (target 0x0043EE30, ~750 строк C++): все ANM-опкоды, `GET_INT_VAR`/
  `GET_FLOAT_VAR`/`GET_TIMED_VECTOR_FLOAT_VAR`/`*_VAR_PTR` через хелперы
  `anm_get_*`, interrupt-обработчик `anm_handle_interrupt`, `AttachScriptChild`,
  `anm_vertex_at_word`, `anm_script_vector_from_angle_magnitude`,
  `anm_signed_count_minus_one`, frame-end обновления (angular velocity, scale
  growth, UV scroll, flag13 offset, все интерполяции, generated radial
  vertices при renderMode==9), `TickScriptTimerScale` → `scriptTimer.Tick()`.
- `AnmLoadedView::CreateVmVariant0-3`, `CreateVmAtScreenVariant0-3`,
  `CreateVmAtWorldVariant0-3` (реальные тела; заглушки из `Gui.rs` удалены).
- Заглушка `AnmVmView::InitializePulsingRadialTrail` (`todo!()`; вызывается
  только при `ANM_OP_RENDER_MODE == 10`).
- Тесты `executescript_tests`: `I_SET`+`END`, `POSITION`/`SCALE`/`WAIT`+`END`,
  `STOP` + velocity/scale growth, `CreateVmVariant0` на пуле менеджера.
- Проверка: `python check_rust_online.py --test` → exit=0 (библиотека+тесты).

### Готово (батч 8 — EclVm.cpp полностью)

- `EclVm.rs`: стек VM (`EclVmStackView::Push/Pop/PopWord/PopInt/PopFloat/
  EnterFrame/LeaveFrame`), чтение/разрешение операндов (`ReadIntValue/ReadInt/
  ReadFloatValue/ReadFloat/ResolveInt/ResolveFloat`), `StartSubroutine`,
  `EclVmContext::Run` (все опкоды 0x00-0x57, FORMAT-traces, extended dispatch),
  `EclVmScriptDatabase::AddScriptData/FindSubroutine`, `EclVmHost::Run/
  SpawnThread/FindThread/StopAllThreads`, `EnemyRunEcl`, все ECL_VM_*
  константы, хелперы `ecl_operand_*`.
- Виртуальные хуки (`LoadPackage`, `ReadEclInt`, `ResolveEclInt`,
  `ReadEclFloat`, `ResolveEclFloat`, `DispatchEclInstruction`) — заглушки
  `todo!()` до порта EnemyEclDispatcher/Enemy.
- Тесты: стек Push/Pop с конверсией типов, Enter/LeaveFrame, AddScriptData+
  FindSubroutine на синтетическом SCPT, `Run` с PUSH_INT/ADD_INT/TERMINATE и
  JUMP_IF_FALSE/LESS_INT.
- Из `SptTest.rs` удалена заглушка `EclVmHost::Run`.

### Готово частично (батч 9 — волна из 6 агентов: ANM draw/Ascii, Stage*, Text*, Enemy.cpp, Player, Main.cpp)

- `AnmManager.rs`: draw-путь (`MixAnmColor`, `SetRenderStateForVm3D/Vm`,
  `DrawInner`, `Clear/FlushVertexBuffer`, `AddSpriteToDrawBuffer`,
  `DrawNoRotation*`, `TranslateRotation`, `Draw2D*`, `ProjectCameraFacingQuad`,
  `DrawMode6/7`, `Project3DQuad`, `Draw3D`, `DrawGeneratedVertices`,
  `QueueSpriteQuad`, `DrawUntextured*`, `DrawTexturedTriangleFan`, `Draw`,
  `DrawLayer`), `SetupVertexBuffer`, `InitializePulsingRadialTrail` +
  `Update/DrawPulsingRadialTrail`, полный `AsciiManagerView` (Initialize/
  OnUpdate/OnDraw*/AddString*/AddFormat*/AddSmallFormatText/DrawStrings/
  DrawGuiStrings/Drop и др.), D3DX-математика локально. В `D3d9View.rs` —
  null-safe обёртки слотов vtable (`SetRenderState`, `SetSamplerState`,
  `SetTextureStageState`, `SetFVF`, `SetTransform`, `DrawPrimitive*`,
  `SetStreamSource`, `SetVertexShader`, `SetViewport`, `CreateVertexBuffer`,
  `D3d9VertexBufferView::Lock/Unlock`).
- `AnmDrawCallbacks.rs`, `AnmRectangle.rs`, `AnmSpecialVmCreate.rs`,
  `AnmVmVertexBuffer.rs`.
- `StageScript.rs`, `StageDraw.rs`, `StageLifecycle.rs`,
  `StageAnimationSlots.rs`, `StageCameraDefaults.rs`, `DecomphelpLeafTypes.rs`
  (StageDraw имеет no-op шимы под будущий `Renderer.rs`; `PreloadAnm` —
  заглушка до загрузчика ANM).
- `TextRenderer.rs` (типы + логика буфера/раскладки; GDI/D3D9-заглушки
  `TODO(Renderer)`), `TextBufferInvertAlpha.rs`, `TextFontRelease.rs`,
  `TextSurfaceComposite.rs`, `TransitionEffect.rs`.
- `Enemy.rs` — `Enemy.cpp` полностью (типы `EnemyEclResource*`,
  `EnemyManagedVm*`, `EnemyCallbackNodeView`; `EnemyManagerClear/Spawn/
  Update/Create/FinalizeDeath/RuntimeUpdate`, `EnemyEclHostBaseView` методы
  ECL-хуков, `EclVmScriptDatabase::CreateHost` и др.); удалена заглушка
  `CreateHost` из `SptTest.rs`.
- `Player.rs` — `Player.hpp` + `Player.cpp` полностью (~3860 строк; `g_Player`
  временно из `BulletManager.rs`).
- `Main.rs` — `Main.cpp` полностью (`GameWindowView` методы, `WinMain`,
  `InitD3D*`, `ResetRenderState`, `CalcExecutableChecksum`, скриншоты, FPS,
  диалог конфигурации; Win32/D3D-заглушки, реальный рендер через Renderer позже).
- Проверка: `python check_rust_online.py --test` → exit=0 (библиотека+тесты,
  45k строк).

### Что консолидировать после батча 9

- `g_Player`/`Player`/`PlayerFloat3`: владелец → `Player.rs`, обновить
  `BulletManager.rs`/`Gui.rs`/`Enemy.rs` (сейчас `Player.rs` использует
  `BulletManager::g_Player`).
- Хуки `EclVm.rs` (`ecl_host_*`, `ecl_load_package`) → связать с реальными
  `EnemyFullObjectView`/`EnemyEclResourceView` методами из `Enemy.rs`.
- `AnmManager.cpp`: загрузка ANM (`ReadAnmEntries`/`LoadAnm`/`PreloadAnm`/
  `ReleaseAnm`/`LoadSurface`/`PreloadSurface`/`ReleaseSurface`, конструктор
  `AnmRenderManagerView`, `AnmLoadedView` ctor/Release) — остаётся; сейчас
  `PreloadAnm`/`ReleaseAnm` — заглушки (`ReleaseAnm` в `AnmManager.rs`,
  `PreloadAnm` в `BulletManager.rs`, `LoadPackage` ECL — в `EclVm.rs`).
- `StageLifecycle::PreloadAnm` trait-стаб, `GameStartupRuntime`
  `SetupVertexBuffer` trait-стаб (затенён настоящим методом), `Main.rs`/
  `MainViewport.rs` trait-стаб `FlushVertexBuffer` — удалить при чистке.
- `EnemyCancel` реальные тела (`EnemyCancelBulletRecord`, `EnemyApplyBulletClear`),
  `GameScoreStateView` методы (`DecayFaith`/`AddRank`/`ExtendFaithTimer` —
  локальные обёртки в `Player.rs`/`Enemy.rs` → перенести в владельца).

### Готово (батч 10 — EnemyEclDispatcher, lasers, items, stats, replay, GameManager, ANM loader)

- `EnemyEclDispatcher.rs` — `EnemyRuntimeView::DispatchEclInstruction` (опкоды
  0x100-0x1B4), `EnemyWrapAngle`, `EnemyDropItemCounts*`, `EnemyCancelManagerView::
  CancelAllBullets/CancelBulletPattern`, `EnemyCancelBulletRecord`,
  `EnemyApplyBulletClear`, `EnemySoundQueueView::QueueSoundCue/Sample`,
  `EnemySetChapter`, `EnemyWaitForEffect`, ECL-аргументные хелперы,
  `EnemyPrepareProjection` и др. Хуки `EclVm.rs` (`ecl_host_*`,
  `ecl_load_package`) связаны с `EnemyFullObjectView`/`EnemyEclResourceView`.
  Остались 3 `todo!()` (`EnemySpawnCancelEffect`, `EnemyCreateCancelVm`,
  `EnemyResolveCancelVm` — функции EnemyCancel.cpp).
- `AnmManager.rs` — загрузчик ANM: `AnmRenderManagerView::construct_at/new`
  (menager 7.3MB + пул + chain-регистрация), `Drop`, `AnmLoadedView::new/
  construct_at/Release/LoadSprite`, `NormalizeAnmTextureFormat`, `ReadAnmEntries`,
  `LoadAnm`, `PreloadAnm`, `PostloadAnmEntry`, `LoadTexture*`,
  `ApplyTextureAlphaBleed`, `LoadSurface`/`PreloadSurface`/`ReleaseSurface`,
  `CopySurfaceToBackbuffer*`, `CaptureToTexture/Surface`, `DrawTextLeft/Right/
  Centered/Inner`, `ServicePreloadedAnms` (свободная функция; вызов в
  `SupervisorModes` обновлён, заглушка удалена). D3DX-текстуры —
  `TODO(Renderer)`-заглушки.
- `EnemyLaser.rs`, `EnemyLaserLine.rs`, `EnemyLaserType1.rs`,
  `EnemyLaserManager.rs`, `EnemyLaserPatternCancel.rs`,
  `EnemyLaserUpdateList.rs`, `LaserInitialize.rs`, `LaserLine.rs`,
  `LaserLinePoint.rs`, `LaserScript.rs`, `LaserClear.rs`, `LaserType1.rs`,
  `LaserType1Clear.rs` (в `LaserLine.rs` — реальный `CheckLaserContact` через
  trait `PlayerLaserContact`; заглушка в `Player.rs` — кандидат на удаление).
- `ItemManager.rs` (`ItemManagerView`, `Spawn/OnUpdate/Draw/ConvertPowerItems`,
  `GameCreateItemManager`, `GameScoreStateView::{AddFaith,DecayFaith,SetFaith,
  SetTimerCurrent,AddRank,ExtendFaithTimer,AddPower}`), `ItemManagerUpdate.rs`
  (главный цикл предметов; `ScriptViewerPopupOwnerView::EmitValuePopup` — todo),
  `ItemPowerDisplay.rs` (`UpdatePowerDisplay`).
- `SpellPanel.rs`/`SpellPanelDraw.rs` (`EnemyGameStateView::{UpdateSpellPanel,
  DrawPanelVms,StartSpell}`, коллбэки), `GameStatistics.rs` + `Load` +
  `RankCount` + `RecordDefaults`, `GameUiVmInterrupts.rs`,
  `PlayerCollision.rs`, `PlayerHudStartSpell.rs`, `PlayerShotTracking.rs`.
- `ReplayManager.rs` — полный `ReplayManager.cpp` (+ `ReplayStageHelpers.rs`,
  `ReplayStageRestore.rs`): запись/воспроизведение/сохранение/загрузка (round-trip
  тест через VFS), USER-блоки, цепочки; `localtime` для строки Date — чистая
  UTC-конверсия.
- `GameManager.rs` — полный `GameManager.cpp` (`OnUpdate`/`OnDraw`/
  `GameManagerInitialize`/`GameManagerCleanup`, стадии/цепи/владельцы;
  FrontEnd/Sound-вызовы — заглушки); `GameObjectReset.rs` — `GameClearLinkedObjects`.
- `SupervisorModes.rs` — `ServicePreloadedAnms` переведён на реальную функцию
  `AnmManager::ServicePreloadedAnms`; `GameManagerLifecycle.rs` — реэкспорт
  `GameManagerInitialize`.
- Проверка: `python check_rust_online.py --test` → exit=0 (библиотека+тесты,
  ~62k строк). `check_rust_online.py` теперь ретраит HTTP 429 от Godbolt.

### Готово (батч 11 — UI/FrontEnd/ScriptViewer/ResultMenu/Ending/Gui/Hint, Sound/Midi/ZWave, ProductBridge/DecomphelpLeafAccessors)

- `FrontEnd.rs` (~7.3k строк) — `FrontEnd.hpp` + `FrontEndLaunch.cpp` +
  `FrontEndLifecycle.cpp` + `FrontEnd.cpp` полностью: все типы/курсоры/меню
  (main/options/key config/difficulty/character/shot/stage/practice/replay/
  score entry/replay save/music room), idle demo, update/draw, `FrontEndInsertScore`,
  `RequestCaptureRectangle`, `FrontEndLoadMusic/PlayMusic`, парсер `musiccmt.txt`,
  ResultMenu/pause-menu функции из `FrontEnd.cpp`, ProductData-строки.
  `FrontEndQueueSoundCommand` делегирует в `Sound.rs`.
- `ScriptViewer.rs`, `ScriptViewerOwners.rs`, `ScriptViewerBombCreate.rs`,
  `ScriptViewerBombEmit.rs`, `ScriptViewerLifecycle.rs`,
  `ScriptViewerNullableDelete.rs`, `ScriptViewerPopupCreate.rs` (+ `Start/Stop/Drop`
  в `ScriptViewerWorker.rs`, `EmitValuePopup` подключён в `ItemManagerUpdate.rs`).
- `ResultMenu.rs`, `ResultMenuLifecycle.rs`, `ResultMenuCleanup.rs`; `Ending.rs`
  (`Ending.hpp`+`.cpp`: `EndingTextVmView::Run` со всеми опкодами,
  `EndingView::LoadScript/Initialize/Update`, `EndingCreate/Delete`, коллбэки).
  `ResultMenu.rs` реэкспортирует реализации из `FrontEnd.rs`
  (`ResultMenuOpenGameOver`, `GameCompleteStageTransition`, `ResultMenuUpdate*`,
  `ResultMenuDraw*`). `Player.rs` реэкспортирует `ResultMenuPendingThree`/
  `ResultMenuOpenGameOver`/`ResultMenuView`.
- `Gui.rs` (~2800 строк) — остаток `Gui.cpp`: полный 24-опкодный интерпретатор
  `GuiMessageVmView::Run`, `GuiView::{Initialize,LoadData,UpdateStageElements,
  destructor,construct_at}`, `GuiCleanupResources`, `GamePrepareGuiReuse414570`,
  `GameResetGui`, `GuiUpdateCallback`, `ScriptViewerCreateGui`,
  `GuiMessageVmView::destructor`; `g_GameAnimationSlots` сведён к
  `StageLifecycle::g_StagePrimary`; `EnemyEffectWaitManager` дополнен полным
  layout (`cancelPosition`); `ResultMenuFindScript`/`GameQueueScaledSoundCommand`/
  `GameCompleteStageTransition` делегируют в `FrontEnd.rs`.
- `Hint.rs` — остаток `Hint.cpp`: `ExportAutomaticHints`, `HintOwnerView::Initialize`,
  `CleanupHintOwner`, `ConsumeEntries`, `Update`, `AddAutomaticEntry`, `AddCaution`,
  байтовые draw-хелперы; все `todo!()` убраны.
- `Sound.rs` — полный `Sound.hpp/cpp` (~2600 строк с тестами): `SoundPlayerView`
  (layout 0x52d0), таблицы `g_SoundCueMetadata`/`g_SoundPlaybackMetadata`/
  `g_SoundFileNames`, `LoadSoundSample` (RIFF/WAVE), `ProcessQueues`, `BgmPlayerThread`,
  `ServiceBgmFades`, `QueueCommand`, `OpenDiskBgm`, `PreparePlayback`,
  `FindWaveChunk`, `ParseBgmFormatTable`, `StartupConfigureSound`,
  `Main*SoundThread`, `FrontEnd*` обёртки; DirectSound — за `AudioBackend` trait
  (`StubAudioBackend`, `TODO(WebAudio)`). `ZWave.rs` — `CWaveFile`/`CSound`/
  `CStreamingSound`/`CSoundManager` (32-битные id в реестрах). `Midi.rs` —
  `MidiTrackView`/`MidiChannelView`/`MidiTimerView`/`MidiOutputView`, парсер и
  планировщик событий; WinMM — no-op шимы в `Platform.rs` (`TODO(WebAudio/WebMIDI)`).
- `ProductBridge.rs` — `ProductBridge.cpp` полностью (placeholder-forwarders,
  `MainDrawCallback`/`MainDrawLateCallback`/`MainDrawFinalCallback`/`MainAddedCallback`,
  `SptTest*` коллбэки, `EnemySpawnCancelEffect`/`EnemyCreateCancelVm`/
  `EnemyResolveCancelVm` — заменены 3 `todo!()` в `EnemyEclDispatcher.rs`);
  `DecomphelpLeafAccessors.rs` — 580 `Fn*`-аксессоров + typed/class-view хелперы;
  `LEAF_GLOB` через shadow-буфер.
- Консолидация: `Sound.rs` реэкспортирует `g_FrontEnd*` из `FrontEnd.rs` и
  `FrontEndLoadMusic/PlayMusic`/`GameStart*SoundState`; `SupervisorModes.rs` —
  `EndingCreate/Delete`, `SoundPlayerView_ServiceBgmFades`, `Main*Callback` из
  реальных модулей, `g_EndingView` → `Ending.rs`; `MainLifecycle.rs` —
  `ScriptViewerWorkerView::Stop`, `SoundPlayerView` (`soundDataLoadState`/
  `QueueCommand`), `MainReleaseTextResources`, `MidiTimerView_StopTimer`/delete;
  `Main.rs` — `MidiTimerView`/`MidiOutputView`, `Main*SoundThread`,
  `ScriptViewerWorkerView_Stop`, `MidiOutputView_*`, удалены trait-стабы
  `FlushVertexBuffer`/`CaptureToTexture/Surface`; `GameStartupRuntime.rs` —
  `SetupVertexBuffer`, `SoundDataLoaderThread` (синхронный запуск из
  `GameInitializeRuntimeSystems`); `Startup.rs` — `AsciiManagerCreate`,
  `StartupConfigureSound`, `CreateStatistics42AF20`/`GameFinalizeStatistics42B1E0`,
  удалены trait-стабы ANM; `GameManager.rs` — реэкспорты `Gui`/`ProductBridge`/
  `ResultMenu*`/`Sound`, `GameCreateOwner42B660`; `Enemy.rs`/`SptTest.rs`/
  `BulletRuntime.rs`/`Player.rs` — заглушки заменены делегированием;
  `AnmPairOwnerDrawCallback` (AnmManager.cpp 0x409230) реализован в
  `EnemyGameStateLifecycle.rs`; trait-стабы `FlushVertexBuffer`/`PreloadAnm`
  удалены из `MainViewport.rs`/`TransitionEffect.rs`/`StageLifecycle.rs`.
- Проверка: `python check_rust_online.py --test` → exit=0 (библиотека+тесты,
  ~87.6k строк). В `web/src` осталось всего 2 `todo!()` (виртуальные
  `EnemyEffectWaitNode::ApplyClear`/`ApplyPatternCancel` — конкретных наследников
  нет в исходниках).

### Осталось консолидировать (после батча 11)

- `Player.rs`/`BulletManager.rs`/`Gui.rs`: свести `Player`/`PlayerFloat3`/`g_Player`
  к `Player.rs` (убрать placeholder-типы из `BulletManager.rs`/`Gui.rs`; сейчас
  есть тонкие касты в `Enemy.rs`/`BulletRuntime.rs`).
- `FrontEnd.rs` vs `ResultMenu.rs`/`Ending.rs`/`Gui.rs`: несколько тонких
  forward-обёрток и локальных копий (`EnsureSelectionVm`, `Ending`'s
  `ending_worker_*`); почистить при желании.
- `GameManager.rs`: `g_GameStageState` дублирует `GameScoreState::g_GameScoreState`;
  при удалении GUI в `GameManagerCleanup` добавить вызов `GuiView::destructor`.
- `EnemyEffectWaitNode::ApplyClear`/`ApplyPatternCancel` — 2 оставшихся `todo!()`
  (виртуальные методы без конкретных наследников в исходниках).
- `AudioBackend` (`Sound.rs`) заменить на WebAudio-реализацию (через `WebBridge`);
  WinMM/DirectSound шимы в `Platform.rs` — no-op.
- `D3DX`-текстуры/surface-вызовы в `AnmManager.rs` и D3D9-вызовы — `TODO(Renderer)`.

### Готово (батч 12 — web-интеграция: Renderer, web-bootstrap, WebAudio)

- `Renderer.rs` (~5.4k строк) — CPU-рендерер + D3D9-совместимые COM-объекты/vtable
  (IDirect3D9, device, vertex buffer, texture, surface), clear/viewport/transform/
  render states (blend, alpha test, z-buffer, cull, fog, scissor), FVF
  (XYZ/XYZRHW + DIFFUSE/SPECULAR/TEXn), DrawPrimitive (list/strip/fan, lines,
  points), DrawPrimitiveUp, VB/texture/surface Lock/Unlock, форматы
  A8R8G8B8/X8R8G8B8/R8G8B8/R5G6B5/X1R5G5B5/A1R5G5B5/A4R4G4B4/R3G3B2/A8R3G3B2/A8,
  D3DXCreateTexture/FromFileInMemoryEx/LoadSurfaceFromMemory/FromFileInMemory/
  FromSurface (BMP/TGA/DDS), present через `Platform::present_frame`. 13 тестов.
  Подключено: `Main::Direct3DCreate9` → `Renderer::create_d3d9_interface()`;
  `AnmManager` `anm_d3dx_*` и `TextRenderer::D3DXLoadSurfaceFromMemory` →
  `Renderer::D3DX*`; `CreateDevice` сам выставляет `g_Direct3DDevice` и
  `g_AnmBackbufferFormat`.
- Web-bootstrap: `Main.rs` — Win32-шимы (фиктивный HWND, CreateGameWindow ok),
  `Main::WebRuntime` (`start()`/`frame()` — неблокирующий пошаговый цикл,
  вынесенный из `WinMain`), `MainServiceWebWorkers()` (однопоточная эмуляция
  Startup/FrontEndLoad/GameManagerLoad/InputDeviceInit/ScriptViewerLoad);
  `Platform::present_frame` + `normalize_path` с `..`; `WebBridge.rs` —
  `web_start`/`web_tick(dt_ms)`/`web_load_archive_bytes`/`web_error_log`;
  `www/app.js` — загрузка th10.dat (input или fetch), `web_start`, RAF-цикл
  `web_tick`, обработка статусов/лога, клавиатурный мост, resume аудио;
  `www/index.html` — canvas 640x480 + `th10Audio.js`; `www/th10Platform.js` —
  `presentFrame` через ImageData; `www/style.css` — масштабирование канваса.
- WebAudio: `WebAudioBackend` (`Sound.rs`, только wasm32) за `AudioBackend` trait
  + `www/th10Audio.js`: DirectSound-буферы → AudioBufferSourceNode/GainNode/
  StereoPanner, SFX/дубликаты/BGM-кольцо (ScriptProcessorNode), громкость
  (hundredths dB), pan, loop, fade, resume по жесту. Native — `StubAudioBackend`.
  `ZWave::HandleWaveStreamNotification` — wasm-гейтинг по play-cursor.
  `SoundPlayerView::Initialize` публикует `g_FrontEndSoundBgmVolume/SfxVolume`
  из конфигурации (иначе BGM молчал до экрана опций).
- Проверка: `python check_rust_online.py --test` → exit=0 (библиотека+тесты,
  ~93k строк). `wasm32`-код (extern-функции wasm-bindgen, WebBridge) онлайн-проверкой
  не компилируется — проверяется `cargo check --target wasm32-unknown-unknown`
  в GitHub Actions.

### Готово (батч 13 — запуск игры в браузере, рендер/ECL/ProductData-алиасы)

- Рендер: `StageDraw` вызывает реальные D3D9-vtable (`SetTransform`/`SetViewport`/
  `SetRenderState`/`Clear`) через `g_Direct3DDevice`/`g_MainSupervisorView.d3dDevice`
  — рисуется 3D-фон/облака и поле; `MainViewport::MainConfigureCamera` публикует
  `g_AnmViewportOwner`, чтобы ANM-куллинг не отбрасывал HUD-панели.
- ProductData: объединены общие 4-байтовые слоты и оверлеи (в `ProductData.asm`
  соседние `LABEL BYTE` без `DB` = один адрес):
  - `g_GameScoreState` = `g_GameStartupState` (0x474C40); поля `unknown44`
    разложены в `dialogIndex/frameCounter0/dialogState/startupValue90/guiValue94`,
    добавлен `rankResetCounter` (0x474C5C); `g_EnemyRank` = `rank`,
    `g_GuiNormal/ExtraExtendScores` восстановлены из нативных значений
    (2M/4M/8M/15M/1G и 3M/10M/1G), иначе срабатывал мгновенный Extend.
  - Сложность: `g_ReplayDifficulty` = `g_EnemyDifficulty` = `g_EnemySpawnLayerIndex`
    = `g_GuiDifficulty` = `g_GameStartingStage` (0x474C74, дефолт Normal=1).
  - `g_EnemyManager` = `g_PlayerDrawGate10` (0x477704) — гейт ввода/выстрелов
    игрока и `value60` = `activeEnemyCount`; `g_GuiView` = `g_ItemPowerDisplayOwner`
    = `g_PlayerDrawGate9EB8` (0x47770C; `value9EB8` = `GuiView::message`);
    `g_GameManager` = `g_BulletUpdateGate` = `g_FpsSampleGateView` =
    `g_GuiResetSession` = `g_PlayerDrawGate54` = `g_ReplayRuntime` =
    `g_ResultGameManager` (0x477810); `g_GameOwner477830` = `g_PlayerDrawGate4`
    (0x477830); `g_ReplayManager` = `g_PlayerUpdateGate10` (0x477838);
    `g_ScriptViewerBomb` = `g_PlayerUpdateGate28` = `g_ItemAutoCollectGate` =
    `g_EnemyAnimationMode` (0x4776EC); `g_AsciiManagerView` = `g_GameEffectUpdate`
    (0x4776E0); `g_GuiInputCurrent` = `g_PlayerInputBits`; `g_AnmGameSpeed` =
    `g_PlayerTimerScale`; `g_FrontEndStageShortcut` = `g_GameLivesOverride`.
  - `g_StagePublishedCamera` (0x491D7C) и оверлеи: `g_AnmBackgroundCameraPosition`
    / `g_EnemyGlobalPositionOffset` = `position`, `g_AnmPosition491DA0` =
    `normalizedDirection`, `g_EnemyViewMatrix/ProjectionMatrix/Viewport` =
    `viewMatrix/projectionMatrix/viewport`, `g_TransitionShakeX/Y` =
    `value0E8/0EC`, `g_AnmPositionOffsetDelta/g_EnemyPositionOffsetDelta` =
    `positionDelta`, `g_AnmPhotoBlend` = `fog`.
  - `g_FpsDisplayMode` = `g_GameTransitionState` = `g_GuiGlobalMode`;
    `g_GameNewSession` = `g_ReplayStageFlags`; `g_ReplayFpsSource` =
    `g_ReplayTimingSource`.
- ECL: исправлен `JUMP_IF_TRUE` в `EclVm::Run` (ложное условие уходило в
  `continue` вместо перехода к следующей инструкции → бесконечный цикл на
  `main` ECL при t=180, из-за чего волны врагов замирали); исправлен дефолт
  сложности, из-за которого на Normal не спавнился первый поток атак; проверено
  в headless Edge: враги двигаются, стреляют (activeBullets растёт), игрок
  стреляет (shots 14), попадания/убийства/счёт работают, следующие волны на
  Normal атакуют после t≈480.
- Проверено в браузере (headless Edge + CDP, `th10-web` артефакт CI): главное
  меню → Normal → Reimu → стадия 1; HUD справа (Normal/HiScore/Score/Player ★★/
  Power 0.00), фон-облака, игрок, враги, пули; ~700+ кадров без зависаний.
- `WebBridge.rs`: временные отладочные `web_debug_render`/`web_debug_game`
  (используются CDP-скриптами проверки; удалить перед релизом).
- WebGL2-бэкенд (`GpuBackend.rs` + `www/th10Gpu.js`, подключён в `Renderer.rs`):
  FBO-цель, шейдерный FVF-пайплайн (текстуры/цвет/альфа-операции/fog/at-test/
  blend/depth/cull/scissor), `present` через `blitFramebuffer`; при отсутствии
  WebGL2 или `?canvas` автоматически используется CPU-рендерер (2D canvas).
  `app.js` фиксирует логический шаг 60 Гц, `index.html`/`style.css` упрощены,
  `th10Platform.js` читает пиксели без копии; `Cargo.toml` — `opt-level=3`,
  `lto`, `codegen-units=1`.

### Следующие шаги

1. Текст на web: `TextRenderer.rs` сейчас использует GDI-заглушки (`TextOutA`/
  `CreateFontA`/`CreateDIBSection` — no-op), поэтому надписи не рисуются. Нужно
  заменить GDI-растеризацию глифов на JS/canvas (offscreen canvas `fillText`
  по CP932→Unicode для системного шрифта) или встроенный растровый шрифт, с
  загрузкой DIB-пикселей в текстуру через `D3DXLoadSurfaceFromMemory`/Renderer.
2. Проверить реальный запуск в браузере (wasm-pack + `web/www`): заголовок,
  Startup → FrontEnd → игра; отладить `GameStageDescriptor`/
  `g_ScriptViewerRouteDescriptor` (сейчас нулевые placeholder-таблицы),
  недостающие ProductData-таблицы, `FindFirstFileA`/enumeration в `ScriptViewer`,
  пути ресурсов в `th10.dat` (ANM/ECL/msg/stage).
3. Производительность CPU-рендерера на wasm (при необходимости — WebGL2-путь
  через `th10Platform`/JS или оптимизация быстрых путей); PNG/JPEG/DXT, если
  внешние текстуры ANM их используют.
4. Персистентность `th10.cfg`/`score.dat`/`thbgm.dat` (localStorage/OPFS) —
  сейчас VFS живёт только в памяти страницы.
5. Консолидация `Player`/`g_Player` и мелких обёрток; почистить оставшиеся
  заглушки `Direct3D9`-стабов в `Main.rs` (заменены Renderer'ом).

## Карта исходных файлов (147 базовых имён)

Статусы: `[x]` портирован, `[~]` частично/каркас, `[ ]` ещё нет.
(Обновлять по мере работы; список сгенерирован из `th10-main/src`.)

### Ядро, платформа, ввод, конфиг

- [x] Decompress, Lzss, PbgFile, ResFile, PbgArchive, ArchiveOrDiskPath, FileSystem
- [x] Rng, RandomMath, RandomAdvance, InputState, GameConfiguration,
      GameErrorContext
- [x] FileSystemPathSuffix, LegacyWindowsVersion, ProcessLaunch,
      GameKeyboardReset, InputPolling, InputKeyboardSnapshot,
      InputWinmmJoystickCapabilities, InputDirectInputDeviceEnum,
      InputDirectInputRange, GameStartupVersion, GameStageDescriptor, GuiScore,
      ReplayTimingSource, SoundFormat
- [~] D3d9View (типы + обёртки vtable; реальные вызовы D3D → Renderer позже)
- [x] MainDebugRecords, GameEffectUpdate
- [~] Main (`Main.hpp` + `Main.cpp`; Win32/D3D-заглушки, реальный рендер позже)
- [x] MainConfiguration
- [x] GameManager (`GameManager.hpp` + `GameManager.cpp`; хуки сведены с
      FrontEnd/Gui/Sound/ProductBridge)
- [x] GameObjectReset
- [x] GameManagerLifecycle (конструктор/`StartModeThread`/`GameManagerCreate`;
      `GameManagerInitialize` → `GameManager.rs`)
- [~] GameUlVmInterrupts (полностью; см. ниже)
- [x] ScriptViewerWorker (`.hpp` + `.cpp`, single-threaded web)
- [~] GameScoreState (типы/глобалы; методы поведения в ItemManager/GameScoreState)
- [x] EnemySoundQueue (очередь Sound.rs/EnemyEclDispatcher.rs)
- [x] SupervisorModes, MainViewport, MainLifecycle, StartupNullableDelete,
      InputDirectInputInit, ReplayChain, ReplayHeaderStamp
- [x] Startup (типы + функции; single-threaded web)
- [x] GameStartupRuntime (синхронный звуковой загрузчик)
- [x] ReplayManager (`.hpp`+`.cpp`+`ReplayStageHelpers`+`ReplayStageRestore`)
- [x] ProductBridge (включая `EnemySpawnCancelEffect`/`EnemyCreateCancelVm`/
      `EnemyResolveCancelVm`; 32-битные касты/leaf-accessors)

### ANM, рендер, текст, аудио

- [~] AnmManager (`.cpp` полностью: VM/списки/интерполяции/ExecuteScript/draw/
      AsciiManager/загрузчик ANM/Surface/Text-Draw; D3DX-текстуры —
      `TODO(Renderer)`-заглушки)
- [x] AnmVmId (`.hpp` + `.cpp` полностью)
- [x] AnmInt3Scale (`Mul<f32>` для `AnmInt3View`)
- [~] AnmLoadedStartScript, AnmVmCreate, AnmVmStartScript
- [x] AnmDrawCallbacks, AnmRectangle, AnmSpecialVmCreate, AnmVmVertexBuffer,
      DecomphelpLeafTypes, StageAnimationSlots, StageCameraDefaults, StageDraw,
      StageScript, TextBufferInvertAlpha, TextFontRelease, TextSurfaceComposite,
      TransitionEffect
- [x] StageLifecycle (загрузчик ANM подключён)
- [~] TextRenderer (типы/логика буфера; GDI/D3D9 → заглушки до Renderer)
- [x] DecomphelpLeafAccessors (580 `Fn*` + typed/class-view), Sound (WebAudio за
      `AudioBackend`-стабом), Midi (WinMM no-op шимы), ZWave

### ECL, геймплей, статистика, replay

- [x] EclWorldAnchor, Chain, EnemyCallback, VmIdInterrupt, EnemyGameStateLifecycle,
      EnemyMotion, EnemyPrimaryResources, ItemResources
- [x] BulletTransform, BulletManager (`.hpp`+тела `.cpp`), BulletPoolCreation,
      BulletRuntime, BulletDraw, BulletLifecycle, BulletCancelArea
- [x] EclVm (`.hpp` + `.cpp`; хуки `ecl_host_*`/`ecl_load_package` связаны с Enemy)
- [x] Enemy (`Enemy.hpp` + `Enemy.cpp`; `EnemyEclDispatcher.cpp` → портирован,
      3 cancel-функции подключены к ProductBridge)
- [~] Player (`Player.hpp` + `Player.cpp`; осталось свести `g_Player`/`PlayerFloat3`
      placeholder из BulletManager/Gui к Player.rs)
- [x] EnemyGameState; [x] EnemyCancel (3 функции в ProductBridge); [x] ItemPowerDisplay
- [x] EnemyPrimaryResources, ItemResources
- [x] EnemyLaser, EnemyLaserLine, EnemyLaserManager, EnemyLaserPatternCancel,
      EnemyLaserType1, EnemyLaserUpdateList, LaserClear, LaserInitialize,
      LaserLine, LaserLinePoint, LaserScript, LaserType1, LaserType1Clear
- [x] ItemManager, ItemManagerUpdate (`EmitValuePopup` подключён), SpellPanel,
      SpellPanelDraw, GameStatistics, GameStatisticsLoad, GameStatisticsRankCount,
      GameStatisticsRecordDefaults, GameUiVmInterrupts,
      ReplayStageHelpers, ReplayStageRestore

### UI, фронтенд, меню, концовки

- [x] GuiDraw, GuiMessage, GuiMessageLeaves, GuiScoreDisplay, GuiSpellNotice,
      HintLoad, SptTest
- [x] Gui (типы + `.cpp` полностью)
- [x] Hint (`.hpp` + `.cpp` полностью)
- [x] FrontEnd, FrontEndLaunch, FrontEndLifecycle, ScriptViewer,
      ScriptViewerBombCreate, ScriptViewerBombEmit, ScriptViewerLifecycle,
      ScriptViewerNullableDelete, ScriptViewerOwners, ScriptViewerPopupCreate,
      ScriptViewerWorker.cpp, ResultMenu, ResultMenuCleanup,
      ResultMenuLifecycle, Ending
