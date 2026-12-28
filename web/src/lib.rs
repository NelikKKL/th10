#![allow(
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    dead_code,
    unused_variables,
    unused_mut,
    unused_imports,
    unused_parens,
    unused_assignments,
    unused_labels,
    unused_unsafe,
    static_mut_refs,
    clippy::all
)]

// Core / platform
pub mod Platform;
pub mod GpuBackend;
pub mod Diag;
pub mod WebBridge;
pub mod FileSystemPathSuffix;
pub mod LegacyWindowsVersion;
pub mod ProcessLaunch;
pub mod GameKeyboardReset;
pub mod InputPolling;
pub mod InputKeyboardSnapshot;
pub mod InputWinmmJoystickCapabilities;
pub mod InputDirectInputDeviceEnum;
pub mod InputDirectInputRange;
pub mod InputDirectInputInit;
pub mod Main;
pub mod MainDebugRecords;
pub mod MainConfiguration;
pub mod MainLifecycle;
pub mod MainViewport;
pub mod SupervisorModes;
pub mod GameManager;
pub mod GameManagerLifecycle;
pub mod GameObjectReset;
pub mod GameStartupRuntime;
pub mod Startup;
pub mod StartupNullableDelete;
pub mod ScriptViewerWorker;

// Compression and archive/image file support
pub mod Decompress;
pub mod Lzss;
pub mod PbgFile;
pub mod ResFile;
pub mod PbgArchive;
pub mod ArchiveOrDiskPath;
pub mod FileSystem;

// RNG / state / configuration
pub mod Rng;
pub mod RandomMath;
pub mod RandomAdvance;
pub mod InputState;
pub mod GameConfiguration;
pub mod GameErrorContext;
pub mod GameScoreState;
pub mod GameStageDescriptor;
pub mod GameStartupVersion;
pub mod GuiScore;
pub mod ReplayTimingSource;
pub mod ReplayManager;
pub mod ReplayChain;
pub mod ReplayHeaderStamp;
pub mod ReplayStageHelpers;
pub mod ReplayStageRestore;
pub mod SoundFormat;
pub mod EnemySoundQueue;
pub mod EclVm;
pub mod EclWorldAnchor;
pub mod EnemyGameState;
pub mod EnemyCancel;
pub mod EnemyPrimaryResources;
pub mod ItemResources;
pub mod ItemPowerDisplay;
pub mod GameEffectUpdate;
pub mod Chain;

// ANM / render structures (headers batch; .cpp bodies are ported separately)
pub mod D3d9View;
pub mod Renderer;
pub mod AnmManager;
pub mod AnmVmId;
pub mod AnmInt3Scale;
pub mod AnmLoadedStartScript;
pub mod AnmVmCreate;
pub mod AnmVmStartScript;
pub mod AnmDrawCallbacks;
pub mod AnmRectangle;
pub mod AnmSpecialVmCreate;
pub mod AnmVmVertexBuffer;
pub mod DecomphelpLeafTypes;
pub mod StageAnimationSlots;
pub mod StageCameraDefaults;
pub mod StageDraw;
pub mod StageLifecycle;
pub mod StageScript;

// Text rendering and transitions
pub mod TextRenderer;
pub mod TextBufferInvertAlpha;
pub mod TextFontRelease;
pub mod TextSurfaceComposite;
pub mod TransitionEffect;

// Gameplay: enemies, bullets, items, UI
pub mod Enemy;
pub mod EnemyEclDispatcher;
pub mod EnemyMotion;
pub mod EnemyCallback;
pub mod EnemyGameStateLifecycle;
pub mod EnemyLaser;
pub mod EnemyLaserLine;
pub mod EnemyLaserType1;
pub mod EnemyLaserManager;
pub mod EnemyLaserPatternCancel;
pub mod EnemyLaserUpdateList;
pub mod LaserClear;
pub mod LaserInitialize;
pub mod LaserLine;
pub mod LaserLinePoint;
pub mod LaserScript;
pub mod LaserType1;
pub mod LaserType1Clear;
pub mod VmIdInterrupt;
pub mod BulletTransform;
pub mod BulletManager;
pub mod BulletPoolCreation;
pub mod BulletRuntime;
pub mod BulletDraw;
pub mod BulletLifecycle;
pub mod BulletCancelArea;
pub mod Player;
pub mod PlayerCollision;
pub mod PlayerHudStartSpell;
pub mod PlayerShotTracking;
pub mod ItemManager;
pub mod ItemManagerUpdate;
pub mod SpellPanel;
pub mod SpellPanelDraw;
pub mod GameStatistics;
pub mod GameStatisticsLoad;
pub mod GameStatisticsRankCount;
pub mod GameStatisticsRecordDefaults;
pub mod GameUiVmInterrupts;
pub mod Gui;
pub mod GuiDraw;
pub mod GuiMessage;
pub mod GuiMessageLeaves;
pub mod GuiScoreDisplay;
pub mod GuiSpellNotice;
pub mod Hint;
pub mod HintLoad;
pub mod SptTest;
pub mod FrontEnd;
pub mod ResultMenu;
pub mod ResultMenuCleanup;
pub mod ResultMenuLifecycle;
pub mod Ending;
pub mod ScriptViewer;
pub mod ScriptViewerOwners;
pub mod ScriptViewerBombCreate;
pub mod ScriptViewerBombEmit;
pub mod ScriptViewerLifecycle;
pub mod ScriptViewerNullableDelete;
pub mod ScriptViewerPopupCreate;
pub mod Sound;
pub mod Midi;
pub mod ZWave;
pub mod ProductBridge;
pub mod DecomphelpLeafAccessors;
