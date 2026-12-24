// Port of MainConfiguration.cpp.
//
// The original reads and validates the serialized 0x34-byte configuration,
// then logs each non-default option and writes the settings back to disk.
// `configuration` aliases g_MainSupervisorView.configuration in the original;
// the option log below reads the passed supervisor, exactly as the source does.

use crate::FileSystem;
use crate::GameConfiguration::{g_DefaultGameKeyBindings, GameConfigurationView};
use crate::GameErrorContext::g_GameErrorContext;
use crate::Main::MainSupervisorView;
use crate::Platform;

// Original Shift-JIS log strings (ProductData.asm 0x46DCB0..0x46DE7C),
// decoded to UTF-8.
pub static g_MainConfigMissingLog: &str =
    "コンフィグデーセが見つからないのど初期化しました\r\n";
pub static g_MainConfigInvalidLog: &str =
    "コンフィグデーセが異常でしたので再初期化しました\r\n";
pub static g_MainConfigOption004Log: &str = "フォグの使用を抑制します\r\n";
pub static g_MainConfigOption001Log: &str = "16Bit のテクスチャの使用を強制します\r\n";
pub static g_MainConfigWindowedLog: &str = "ウィンドウモードど起動します\r\n";
pub static g_MainConfigOption002Log: &str = "リファレンスラスセライザを強制します\r\n";
pub static g_MainConfigOption008Log: &str =
    "パッド、キーボードの入力に DirectInput を使用しません\r\n";
pub static g_MainConfigOption010Log: &str = "ＢＧＭをメモリに読み込みます\r\n";
pub static g_MainConfigOption020Log: &str = "垂直同期を取りません\r\n";
pub static g_MainConfigOption040Log: &str = "文字描画の環境を自動検出しません\r\n";
pub static g_MainConfigWriteError: &str = "ファイルが書き出せません %s\r\n";
pub static g_MainConfigWriteAdvice: &str =
    "フォルダが書込み禁止属性になっていりか、ディスクがいっぱいいっぱいるなってませんか？\r\n";

// Target420870..420A85 reads the shared settings, validates and writes them back.
pub fn MainLoadConfiguration(path: &str, supervisor: *mut MainSupervisorView) -> i32 {
    unsafe {
        let configuration: &mut GameConfigurationView =
            &mut (*core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView)).configuration;
        configuration.ResetDefaults();

        let mut size: i32 = 0;
        let data = FileSystem::OpenFile(path, Some(&mut size), 1);
        let mut configurationLoaded = false;
        match data {
            None => {
                (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainConfigMissingLog);
            }
            Some(bytes) => {
                // memcpy(&configuration, data, sizeof(configuration)); a short
                // file only overwrites the leading bytes before the size check.
                let copySize = bytes
                    .len()
                    .min(core::mem::size_of::<GameConfigurationView>());
                core::ptr::copy_nonoverlapping(
                    bytes.as_ptr(),
                    configuration as *mut GameConfigurationView as *mut u8,
                    copySize,
                );
                if (configuration.colorMode as u8) < 2
                    && configuration.unknown01B < 3
                    && configuration.unknown01C < 2
                    && configuration.windowed < 2
                    && configuration.frameskip < 3
                    && configuration.unknown01F < 3
                    && configuration.format == 0x100003
                    && size == core::mem::size_of::<GameConfigurationView>() as i32
                {
                    g_DefaultGameKeyBindings = configuration.keyBindings;
                    configurationLoaded = true;
                } else {
                    (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainConfigInvalidLog);
                }
            }
        }

        if !configurationLoaded {
            configuration.ResetDefaults();
        }

        (*supervisor).disableVsync = 0;
        if ((*supervisor).configuration.options & 4) != 0 {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainConfigOption004Log);
        }
        if ((*supervisor).configuration.options & 1) != 0 {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainConfigOption001Log);
        }
        if (*supervisor).configuration.windowed != 0 {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainConfigWindowedLog);
        }
        if ((*supervisor).configuration.options & 2) != 0 {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainConfigOption002Log);
        }
        if ((*supervisor).configuration.options & 8) != 0 {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainConfigOption008Log);
        }
        if ((*supervisor).configuration.options & 0x10) != 0 {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainConfigOption010Log);
        }
        if ((*supervisor).configuration.options & 0x20) != 0 {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainConfigOption020Log);
            (*core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView)).disableVsync = 1;
        }
        if ((*supervisor).configuration.options & 0x40) != 0 {
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Log(g_MainConfigOption040Log);
        }

        let configurationBytes = core::slice::from_raw_parts(
            configuration as *const GameConfigurationView as *const u8,
            core::mem::size_of::<GameConfigurationView>(),
        );
        if FileSystem::WriteFile(
            path,
            configurationBytes,
            core::mem::size_of::<GameConfigurationView>() as u32,
        ) != 0
        {
            // Fatal(g_MainConfigWriteError, path): the Rust Fatal takes one
            // formatted string, so the %s placeholder is expanded here.
            let expanded = format!("ファイルが書き出せません {}\r\n", path);
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Fatal(&expanded);
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).Fatal(g_MainConfigWriteAdvice);
            return -1;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    const CONFIG_SIZE: usize = core::mem::size_of::<GameConfigurationView>();

    #[test]
    fn missing_config_resets_defaults_and_writes_back() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            Platform::vfs_remove_file("th10.cfg");
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).ResetBuffer();
            (*core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView)) =
                MainSupervisorView::zeroed();

            let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
            assert_eq!(MainLoadConfiguration("th10.cfg", supervisor), 0);

            let written = Platform::vfs_read_file("th10.cfg").expect("config written");
            assert_eq!(written.len(), CONFIG_SIZE);
            // format lives at offset 0 of the serialized structure.
            assert_eq!(
                u32::from_le_bytes(written[0..4].try_into().unwrap()),
                0x100003
            );
            // Defaults restored: bgmVolume=100 at 0x20, sfxVolume=80 at 0x21.
            assert_eq!(written[0x20], 100);
            assert_eq!(written[0x21], 80);

            Platform::vfs_remove_file("th10.cfg");
        }
    }

    #[test]
    fn valid_config_is_loaded() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let mut bytes = vec![0u8; CONFIG_SIZE];
            bytes[0..4].copy_from_slice(&0x100003u32.to_le_bytes()); // format
            bytes[0x1d] = 1; // windowed
            bytes[0x20] = 100; // bgmVolume
            bytes[0x21] = 80; // sfxVolume
            Platform::vfs_put_file("th10.cfg", &bytes);
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).ResetBuffer();
            (*core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView)) =
                MainSupervisorView::zeroed();

            let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
            assert_eq!(MainLoadConfiguration("th10.cfg", supervisor), 0);

            let configuration = &(*core::ptr::addr_of!(crate::Main::g_MainSupervisorView)).configuration;
            assert_eq!(configuration.format, 0x100003);
            assert_eq!(configuration.windowed, 1);
            assert_eq!(configuration.bgmVolume, 100);

            Platform::vfs_remove_file("th10.cfg");
        }
    }

    #[test]
    fn invalid_config_resets_defaults() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            let bytes = vec![0xFFu8; CONFIG_SIZE];
            Platform::vfs_put_file("th10.cfg", &bytes);
            (*core::ptr::addr_of_mut!(g_GameErrorContext)).ResetBuffer();
            (*core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView)) =
                MainSupervisorView::zeroed();

            let supervisor = core::ptr::addr_of_mut!(crate::Main::g_MainSupervisorView);
            assert_eq!(MainLoadConfiguration("th10.cfg", supervisor), 0);

            let configuration = &(*core::ptr::addr_of!(crate::Main::g_MainSupervisorView)).configuration;
            assert_eq!(configuration.format, 0x100003);
            assert_eq!(configuration.bgmVolume, 100);

            Platform::vfs_remove_file("th10.cfg");
        }
    }
}
