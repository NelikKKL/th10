// Thin wasm-bindgen exports for the JS shell. This is new web-layer code.

use wasm_bindgen::prelude::*;

use crate::Main::{WebRuntime, WebRuntimeState};
use crate::PbgArchive::g_MainPbgArchive;
use crate::Platform;

#[wasm_bindgen]
pub fn web_init() -> String {
    // The VFS / platform layer is lazy-initialized on first use; nothing to
    // allocate here beyond reporting the core version to the page.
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

// Store th10.dat directly in the VFS (used by fetch() bootstrap without a
// file input). Path is normalized by Platform::vfs_put_file.
#[wasm_bindgen]
pub fn web_load_archive_bytes(data: Vec<u8>) {
    Platform::vfs_put_file("th10.dat", &data);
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

// Load th10.dat from the VFS, run the WinMain pre-loop bootstrap once and
// leave the runtime ready for web_tick() frames.
// Returns "ok: ..." on success, "closed" if the runtime already finished, or
// "error: ..." with the reason (and web_error_log() has the game's log).
#[wasm_bindgen]
pub fn web_start() -> String {
    if !Platform::vfs_file_exists("th10.dat") {
        return "error: th10.dat is not loaded".to_string();
    }

    let archive_loaded = unsafe {
        let archive = &mut *core::ptr::addr_of_mut!(g_MainPbgArchive);
        if archive.m_NumOfEntries <= 0 {
            archive.Load("th10.dat")
        } else {
            true
        }
    };
    if !archive_loaded {
        return "error: failed to parse th10.dat".to_string();
    }

    let result = unsafe { WebRuntime::start() };
    if result == 0 {
        let state = unsafe { WebRuntime::current_state() };
        if state == WebRuntimeState::Closed {
            return "closed".to_string();
        }
        let mode = unsafe { WebRuntime::current_mode() };
        return format!("ok: runtime started (mode={})", mode);
    }
    if result > 0 {
        return "closed".to_string();
    }

    let message = unsafe { WebRuntime::error_message() };
    if message.is_empty() {
        "error: runtime start failed".to_string()
    } else {
        format!("error: {}", message)
    }
}

// Advance one frame. Returns "running ..." while the game runs, "closed" when
// it exited normally, or "error: ..." on failure.
#[wasm_bindgen]
pub fn web_tick(dt_ms: f64) -> String {
    let _ = dt_ms;
    let result = unsafe { WebRuntime::frame() };
    match result {
        0 => {
            let mode = unsafe { WebRuntime::current_mode() };
            let frames = unsafe { WebRuntime::frame_count() };
            format!("running mode={} frames={}", mode, frames)
        }
        1 => "closed".to_string(),
        _ => {
            let message = unsafe { WebRuntime::error_message() };
            if message.is_empty() {
                "error".to_string()
            } else {
                format!("error: {}", message)
            }
        }
    }
}

// Dump the in-memory GameErrorContext buffer (decoded lossily to UTF-8) so the
// page can show startup diagnostics.
#[wasm_bindgen]
pub fn web_error_log() -> String {
    unsafe {
        let context = &*core::ptr::addr_of!(crate::GameErrorContext::g_GameErrorContext);
        String::from_utf8_lossy(&context.m_Buffer).into_owned()
    }
}

// Temporary runtime diagnostics for the in-browser bring-up.
#[wasm_bindgen]
pub fn web_debug_render() -> String {
    unsafe {
        let r = &*core::ptr::addr_of!(crate::Renderer::g_Renderer);
        let mut nonblack = 0usize;
        let mut opaque = 0usize;
        for p in r.pixels.chunks_exact(4) {
            if (p[0] | p[1] | p[2]) != 0 {
                nonblack += 1;
            }
            if p[3] != 0 {
                opaque += 1;
            }
        }
        let rs = &r.render_state;
        let st = &r.stages[0];
        let mut out = format!(
            "renderer pixels={} nonblack={} opaque={} device={:p} fvf={:#x} bound_tex={:p} last_verts={} vp={}x{}+{}+{} \
             rs[zen={} zwr={} zfunc={} blend={} src={} dst={} cull={} atest={} aref={} afunc={} cwrite={} fog={}/{}] \
             tss[op={} a1={} a2={} aop={} aa1={} aa2={}]",
            r.pixels.len(),
            nonblack,
            opaque,
            r.device,
            r.fvf,
            r.bound_texture,
            r.scratch_verts.len(),
            r.viewport.width,
            r.viewport.height,
            r.viewport.x,
            r.viewport.y,
            rs.zenable,
            rs.zwriteenable,
            rs.zfunc,
            rs.alphablendenable,
            rs.srcblend,
            rs.destblend,
            rs.cullmode,
            rs.alphatestenable,
            rs.alpharef,
            rs.alphafunc,
            rs.colorwriteenable,
            rs.fogenable,
            rs.fogvertexmode,
            st.colorop,
            st.colorarg1,
            st.colorarg2,
            st.alphaop,
            st.alphaarg1,
            st.alphaarg2,
        );
        let anm = crate::AnmManager::g_AnmRenderManagerView;
        if anm.is_null() {
            out.push_str(" anm=null");
        } else {
            let mut loaded = 0usize;
            let mut sprites = 0i32;
            for i in 0..33usize {
                let p = (*anm).loadedAnms[i];
                if !p.is_null() {
                    loaded += 1;
                    sprites += (*p).totalSprites;
                }
            }
            out.push_str(&format!(
                " anm={:p} loaded={} totalSprites={} spritesToDraw={} flushes={} vms={}",
                anm,
                loaded,
                sprites,
                (*anm).spritesToDraw,
                (*anm).flushesThisFrame,
                (*anm).vmsProcessedThisFrame,
            ));
            for slot in [0usize, 2, 25, 26] {
                let p = (*anm).loadedAnms[slot];
                if p.is_null() {
                    continue;
                }
                out.push_str(&format!(
                    " slot{}[entries={} sprites={} tex0={:?}]",
                    slot,
                    (*p).totalEntries,
                    (*p).totalSprites,
                    (*p).textures
                ));
                if !(*p).textures.is_null() && (*p).totalEntries > 0 {
                    let tex = (*(*p).textures).texture;
                    if tex.is_null() {
                        out.push_str(" tex0=null");
                    } else {
                        let rt = tex as *const crate::Renderer::RendererTexture;
                        let data = &(*rt).surface.data;
                        let mut nz = 0usize;
                        let stride = data.len() / 97 + 1;
                        let mut i = 0usize;
                        while i < data.len() {
                            if data[i] != 0 {
                                nz += 1;
                            }
                            i += stride;
                        }
                        out.push_str(&format!(
                            " tex0={}x{} fmt={} bytes={} nz={} first={:?}",
                            (*rt).width,
                            (*rt).height,
                            (*rt).format,
                            data.len(),
                            nz,
                            &data[..data.len().min(8)],
                        ));
                    }
                }
            }
        }
        let front = crate::FrontEnd::g_FrontEndControllerView;
        if front.is_null() {
            out.push_str(" front=null");
        } else {
            out.push_str(&format!(
                " front={:p} frontAnm={:p} titleAnm={:p} screen={}",
                front,
                (*front).frontAnm,
                (*front).titleAnm,
                (*front).screenState,
            ));
        }
        out
    }
}
