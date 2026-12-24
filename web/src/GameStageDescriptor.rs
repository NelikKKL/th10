// Port of GameStageDescriptor.hpp.

pub struct GameStageUpdateView {
    pub resourceIndex: i32,
    pub menuPath: Option<String>,
    pub unknown008: u32,
    pub enemyPath: Option<String>,
    pub musicPaths: [Option<String>; 2],
    pub unknown018: [u8; 0x0c],
    pub musicIndex: i32,
    pub value28: i32,
    pub unknown02C: u32,
}

impl GameStageUpdateView {
    pub const fn new() -> Self {
        Self {
            resourceIndex: 0,
            menuPath: None,
            unknown008: 0,
            enemyPath: None,
            musicPaths: [None, None],
            unknown018: [0; 0x0c],
            musicIndex: 0,
            value28: 0,
            unknown02C: 0,
        }
    }
}

pub static mut g_GameStageUpdate: *mut GameStageUpdateView = core::ptr::null_mut();
