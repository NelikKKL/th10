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

// Register a large read-only file (thbgm.dat) that stays in JS memory and is
// read on demand via th10Platform.readFileChunk.
#[wasm_bindgen]
pub fn web_register_stream_file(name: &str, size: u32) {
    Platform::vfs_register_stream(name, size as usize);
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
    #[cfg(target_arch = "wasm32")]
    std::panic::set_hook(Box::new(|info| console_error(&info.to_string())));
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

// Temporary detailed game-state diagnostics for bring-up.
#[wasm_bindgen]
pub fn web_debug_game() -> String {
    unsafe {
        use crate::AnmManager::{g_AnmRenderManagerView, AnmVmView};
        let mut out = String::new();
        let anm = g_AnmRenderManagerView;
        if anm.is_null() {
            out.push_str("anm=null\n");
        } else {
            out.push_str(&format!("anm={:p} primaryHead={:p} screenShake=({},{})\n",
                anm, (*anm).primaryVmListHead, (*anm).screenShakeX, (*anm).screenShakeY));
            for i in 0..33usize {
                let p = (*anm).loadedAnms[i];
                if p.is_null() { continue; }
                let mut texinfo = String::new();
                if !(*p).textures.is_null() && (*p).totalEntries > 0 {
                    let tex = (*(*p).textures).texture;
                    if tex.is_null() {
                        texinfo.push_str(" tex0=null");
                    } else {
                        let rt = tex as *const crate::Renderer::RendererTexture;
                        let mut nz = 0usize;
                        let data = &(*rt).surface.data;
                        let step = (data.len() / 509).max(1);
                        let mut k = 0usize;
                        while k < data.len() { if data[k] != 0 { nz += 1; } k += step; }
                        texinfo.push_str(&format!(" tex0={}x{} fmt={} nz={}", (*rt).width, (*rt).height, (*rt).format, nz));
                    }
                }
                out.push_str(&format!("slot{} entries={} sprites={} pending={} texes={}{}\n",
                    i, (*p).totalEntries, (*p).totalSprites, (*p).pendingLoadCount, (*p).totalEntries, texinfo));
            }
        }
        let gui = crate::Gui::g_GuiView;
        if gui.is_null() {
            out.push_str("gui=null\n");
        } else {
            let upd = (*gui).updateCallback as *const crate::Chain::ChainElem;
            let drw = (*gui).drawCallback as *const crate::Chain::ChainElem;
            out.push_str(&format!(
                "gui={:p} flags={:#x} frame={} front={:p} stageUi={:p} updElem={:p} updFlags={:#x} drwElem={:p} drwFlags={:#x} msg={:p}\n",
                gui, (*gui).guiFlags, (*gui).frameTimer.current, (*gui).frontAnm, (*gui).stageUiAnm,
                upd, if upd.is_null() { 0 } else { (*upd).flags },
                drw, if drw.is_null() { 0 } else { (*drw).flags },
                (*gui).message,
            ));
            unsafe fn vm_info(label: &str, vm: *mut crate::AnmManager::AnmVmView) -> String {
                if vm.is_null() { return format!("{} null", label); }
                let ci = (*vm).currentInstruction;
                let (ci_op, ci_time, ci_sz) = if ci.is_null() { (0i16, 0i16, 0u16) } else { ((*ci).opcode, (*ci).time, (*ci).size) };
                format!(
                    "{} flags={:#x} color={:#x} pos=({:.1},{:.1},{:.1}) off=({:.1},{:.1}) layer={} spr={} ({:.0}x{:.0}) ci={:p}(op={} t={} sz={}) curT={} anm={:p}",
                    label, (*vm).flags35C, (*vm).primaryColor.value,
                    (*vm).position.x, (*vm).position.y, (*vm).position.z,
                    (*vm).positionOffset.x, (*vm).positionOffset.y,
                    (*vm).renderLayer, (*vm).activeSpriteIndex, (*vm).spriteWidth, (*vm).spriteHeight,
                    ci, ci_op, ci_time, ci_sz, (*vm).scriptTimer.current, (*vm).anmFile,
                )
            }
            out.push_str(&vm_info("d0[0]", &mut (*gui).displayVms0[0] as *mut AnmVmView));
            out.push('\n');
            out.push_str(&vm_info("d1[1]", &mut (*gui).displayVms1[1] as *mut AnmVmView));
            out.push('\n');
            out.push_str(&vm_info("d2[0]", &mut (*gui).displayVms2[0] as *mut AnmVmView));
            out.push('\n');
            out.push_str(&vm_info("d3[0]", &mut (*gui).displayVms3[0] as *mut AnmVmView));
            out.push('\n');
            out.push_str(&vm_info("d5[0]", &mut (*gui).displayVms5[0] as *mut AnmVmView));
            out.push('\n');
            out.push_str(&vm_info("d5[1]", &mut (*gui).displayVms5[1] as *mut AnmVmView));
            out.push('\n');
        }
        let stage = crate::StageLifecycle::g_StagePrimary;
        if stage.is_null() {
            out.push_str("stage=null\n");
        } else {
            let ci = (*stage).instruction;
            out.push_str(&format!(
                "stage={:p} flags={:#x} frame={} timer={} ci={:p} vis={} cull={} draw={} vp={}x{}+{}+{} cam=({:.1},{:.1},{:.1}) dir=({:.1},{:.1},{:.1}) objVms={:p} vms0={:p} anm={:p}\n",
                stage, (*stage).flags, (*stage).frame, (*stage).scriptTimer.current, ci,
                (*stage).visibleObjectCount, (*stage).culledObjectCount, (*stage).drawCount,
                (*stage).camera.viewport.width, (*stage).camera.viewport.height, (*stage).camera.viewport.x, (*stage).camera.viewport.y,
                (*stage).camera.position.x, (*stage).camera.position.y, (*stage).camera.position.z,
                (*stage).camera.direction.x, (*stage).camera.direction.y, (*stage).camera.direction.z,
                (*stage).objectVms, (*stage).scriptVms.as_ptr(), (*stage).anm,
            ));
        }
        out.push_str(&format!(
            "diff enemy={} spawnLayer={} selDiff={} stage={} bullets={:p} activeBullets={}\n",
            crate::Enemy::g_EnemyDifficulty,
            crate::Enemy::g_EnemySpawnLayerIndex,
            crate::ReplayManager::g_ReplayDifficulty,
            crate::GameScoreState::g_GameScoreState.selectedStage,
            crate::BulletManager::g_ScriptViewerBullets,
            if crate::BulletManager::g_ScriptViewerBullets.is_null() { -1 } else { (*crate::BulletManager::g_ScriptViewerBullets).activeBulletCount },
        ));
        let player = crate::BulletManager::g_Player as *mut crate::Player::Player;
        if player.is_null() {
            out.push_str("player=null\n");
        } else {
            let mut activeShots = 0usize;
            for shot in (*player).shots.iter() {
                if shot.state != 0 {
                    activeShots += 1;
                }
            }
            out.push_str(&format!(
                "player={:p} pos=({:.1},{:.1}) state={} power={} input={:#x} guiIn={:#x} guiEdges={:#x} raw={:#x} pressed={:#x} score={} faith={} lives={} shots={} runtimeFlags={:#x} livesOverride={} bomb={:p} gui={:p} msg={:p}\n",
                player,
                (*player).drawPosition.x,
                (*player).drawPosition.y,
                (*player).runtimeState,
                crate::GameScoreState::g_GameScoreState.power,
                crate::Player::g_PlayerInputBits,
                crate::Gui::g_GuiInputCurrent,
                crate::Gui::g_GuiInputEdges,
                crate::InputState::g_FrontEndInput.raw(),
                crate::InputState::g_FrontEndInput.pressed,
                crate::GameScoreState::g_GameScoreState.score,
                crate::GameScoreState::g_GameScoreState.faith,
                crate::GameScoreState::g_GameScoreState.history.selection.unknown030,
                activeShots,
                crate::Gui::g_GameRuntimeFlags,
                crate::GameManager::g_GameLivesOverride,
                crate::Player::g_ScriptViewerBomb,
                crate::Gui::g_GuiView,
                if crate::Gui::g_GuiView.is_null() {
                    core::ptr::null_mut()
                } else {
                    (*crate::Gui::g_GuiView).message
                },
            ));
        }
        out.push_str(&format!(
            "eclBudget hit={} pc={:#x} op={} ct={:.1} it={} df={:#x} ctx={:p} host={:p} loc={:?}\n",
            crate::EclVm::g_EclVmBudgetHit,
            crate::EclVm::g_EclVmBudgetPc,
            crate::EclVm::g_EclVmBudgetOpcode,
            crate::EclVm::g_EclVmBudgetCurTime,
            crate::EclVm::g_EclVmBudgetInstrTime,
            crate::EclVm::g_EclVmBudgetDiff,
            crate::EclVm::g_EclVmBudgetContext,
            crate::EclVm::g_EclVmBudgetHost,
            crate::EclVm::g_EclVmBudgetLocal,
        ));
        let front = crate::FrontEnd::g_FrontEndControllerView;
        if !front.is_null() {
            out.push_str(&format!(
                "front={:p} screen={} state={} cur={} count={}\n",
                front,
                (*front).screen,
                (*front).screenState,
                (*front).cursor.current,
                (*front).cursor.count,
            ));
        }
        let mgr = crate::Gui::g_EnemyManager;
        if mgr.is_null() {
            out.push_str("enemyMgr=null\n");
        } else {
            out.push_str(&format!("enemyMgr={:p} active={} spawned={} db={:p}\n",
                mgr, (*mgr).activeEnemyCount, (*mgr).spawnCounter, (*mgr).scriptDatabase));
            let mut node = (*mgr).enemyListHead;
            let mut count = 0usize;
            while !node.is_null() && count < 8 {
                let e = (*node).enemy;
                if !e.is_null() {
                    let ctx = (*e).activeEclContext;
                    let (ci, ctime, cinst) = if ctx.is_null() {
                        (core::ptr::null_mut::<crate::Enemy::EnemyEclInstructionView>(), 0.0f32, core::ptr::null_mut::<crate::EclVm::EclVmInstruction>())
                    } else {
                        ((*ctx).currentInstruction, (*ctx).currentTime(), (*ctx).currentInstruction as *mut crate::EclVm::EclVmInstruction)
                    };
                    let (op, ct, csz) = if cinst.is_null() { (0i16, 0i32, 0u16) } else { ((*cinst).opcode, (*cinst).time, (*cinst).size) };
                    let host = e as *mut crate::EclVm::EclVmHost;
                    let tl_next = (*host).threadList.next;
                    let tl_ctx = (*host).threadList.context;
                    out.push_str(&format!(
                        " e{}={:p} flags={:#x} life={} pos=({:.1},{:.1}) timer={} ci={:p}(op={} t={} sz={}) time={:.1} stackTop={} mask={:#x} f1028={:#x} mirror={:p} owned={:p} v1038={} tlNext={:p} tlCtx={:p} embCtx={:p}\n",
                        count, e, (*e).runtime.flags, (*e).runtime.life,
                        (*e).runtime.worldMotion.position.x, (*e).runtime.worldMotion.position.y,
                        (*e).runtime.updateTimer.current,
                        ci, op, ct, csz, ctime,
                        if ctx.is_null() { 0 } else { (*ctx).stack.stackTop },
                        (*e).spawnLayerMask, (*e).flags1028, (*e).eclContextMirror, (*e).ownedAllocations, (*e).value1038,
                        tl_next, tl_ctx, (*e).activeEclContext,
                    ));
                }
                node = (*node).next;
                count += 1;
            }
        }
        out
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(message: &str);
}

/// Counters for the ?debug overlay.
#[wasm_bindgen]
pub fn web_diag() -> String {
    crate::Diag::report()
}
