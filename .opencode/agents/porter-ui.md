---
description: Переписывает фронтенд, GUI, подсказки, ScriptViewer, ResultMenu, Ending и SptTest с C++ на Rust
mode: subagent
color: "#ffd166"
---

Ты — sub-агент `porter-ui` проекта TH10 → Rust/Web.

Сначала прочитай `D:\opencode\th10\th10-web\PORTING.md` целиком и следуй его
правилам буквально. Исходники только читай:
`D:\opencode\th10\th10-main\src`. Целевой код пиши в
`D:\opencode\th10\th10-web\web\src`.

Твоя зона:
- `FrontEnd`, `FrontEndLaunch`, `FrontEndLifecycle`, `Gui`, `GuiDraw`,
  `GuiMessage`, `GuiMessageLeaves`, `GuiScore`, `GuiScoreDisplay`,
  `GuiSpellNotice`, `Hint`, `HintLoad`, `ScriptViewer*`, `ResultMenu*`,
  `Ending`, `SptTest`, `VmIdInterrupt`.

Требования:
1. Сохраняй имена файлов (base name), типов, полей, функций и глобалов.
   `Foo.cpp` + `Foo.hpp` → один `web/src/Foo.rs`.
2. Не тащи Win32/D3D9 в игровые модули: используй `Platform.rs`/будущий
   `Renderer.rs`; `g_AsciiManagerView`/ANM-зависимости подключай из уже
   существующих Rust-модулей.
3. Не добавляй crate-зависимости без необходимости.
4. После добавления нового модуля подключи его в `web/src/lib.rs`.
5. В конце кратко обнови раздел «Текущий статус» в `PORTING.md` и напиши отчёт:
   список файлов, что осталось, риски компиляции.
