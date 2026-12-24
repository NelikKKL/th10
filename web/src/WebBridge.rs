// Thin wasm-bindgen exports for the JS shell. This is new web-layer code.

use wasm_bindgen::prelude::*;

use crate::PbgArchive::g_MainPbgArchive;
use crate::Platform;

#[wasm_bindgen]
pub fn web_init() -> String {
    "th10-web: rust core initialized".to_string()
}

#[wasm_bindgen]
pub fn web_register_file(name: &str, data: Vec<u8>) {
    Platform::vfs_put_file(name, &data);
}

#[wasm_bindgen]
pub fn web_register_resource(name: &str, data: Vec<u8>) {
    Platform::resource_put(name, &data);
}

#[wasm_bindgen]
pub fn web_load_main_archive(filename: &str) -> bool {
    unsafe { (*core::ptr::addr_of_mut!(g_MainPbgArchive)).Load(filename) }
}

#[wasm_bindgen]
pub fn web_list_archive_entries() -> String {
    let archive = unsafe { &*core::ptr::addr_of!(g_MainPbgArchive) };
    let mut lines = String::new();
    if let Some(entries) = &archive.m_Entries {
        let count = archive.m_NumOfEntries.max(0) as usize;
        let limit = count.min(entries.len());
        let mut i = 0usize;
        while i < limit {
            if let Some(name) = &entries[i].filename {
                lines.push_str(name);
                lines.push('\t');
                lines.push_str(&entries[i].decompressedSize.to_string());
                lines.push('\n');
            }
            i += 1;
        }
    }
    lines
}

#[wasm_bindgen]
pub fn web_read_archive_entry(name: &str) -> Vec<u8> {
    unsafe {
        (*core::ptr::addr_of_mut!(g_MainPbgArchive))
            .ReadDecompressEntry(name, None)
            .unwrap_or_default()
    }
}

#[wasm_bindgen]
pub fn web_vfs_list_files() -> String {
    Platform::vfs_list_files().join("\n")
}

#[wasm_bindgen]
pub fn web_set_key_state(vk: u32, pressed: bool) {
    Platform::set_key_state(vk, pressed);
}

#[wasm_bindgen]
pub fn web_clear_keyboard_state() {
    Platform::clear_keyboard_state();
}
