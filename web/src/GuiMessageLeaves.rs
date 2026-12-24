// Port of GuiMessageLeaves.cpp: text-decode and stage-route leaves used by GUI
// messages (th10::leaf::Fn00417010 and Fn004175E0).

use core::ffi::c_void;

// Original leaf writes to the fixed global buffer 0x497D40. The size is not
// encoded in the source; 512 bytes covers a decoded dialogue line.
static mut g_GuiMessageDecodedText497D40: [u8; 512] = [0; 512];

// Original stage-route table at 0x474788: records are 0x30 bytes. The observed
// stage selector allows indices 0..7 (the write is skipped only once the field
// reaches 7, so index 7 can be published). Kept local for consolidation with
// ScriptViewer/GameManager stage route data.
static mut g_GuiStageRouteRecords474788: [[u8; 0x30]; 8] = [[0; 0x30]; 8];

// th10::leaf::Fn00417010(u8 *p0)
// Decode the XOR-encrypted dialogue text in place into the global buffer and
// return the buffer start.
pub unsafe fn Fn00417010(p0: *mut u8) -> *mut u8 {
    let mut key: u8 = 0x77;
    let mut increment: u8 = 7;
    let output = core::ptr::addr_of_mut!(g_GuiMessageDecodedText497D40) as *mut u8;
    let mut out = output;
    let mut input = p0;
    loop {
        let decoded = key ^ *input;
        *out = decoded;
        out = out.add(1);
        key = key.wrapping_add(increment);
        input = input.add(1);
        increment = increment.wrapping_add(0x10);
        if decoded == 0 {
            break;
        }
    }
    output
}

// th10::leaf::Fn004175E0(u8 *p0)
// p0 is the shared stage-state buffer; +0x3C holds the stage selector.
pub unsafe fn Fn004175E0(p0: *mut u8) {
    let stageField = p0.add(0x3c) as *mut u32;
    let mut stage = *stageField;
    if (stage as i32) < 7 {
        stage = stage.wrapping_add(1);
        *stageField = stage;
    }
    let tableBase =
        core::ptr::addr_of_mut!(g_GuiStageRouteRecords474788) as *mut u8;
    let route = tableBase
        .wrapping_add((stage as usize).wrapping_mul(0x30)) as *mut c_void;
    crate::Gui::g_ScriptViewerStageRoute = route;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fn00417010_decodes_xor_stream() {
        // Encode "Hi!\0" with the same key/increment schedule.
        let plain = b"Hi!\0";
        let mut encoded = [0u8; 4];
        let mut key: u8 = 0x77;
        let mut increment: u8 = 7;
        for i in 0..plain.len() {
            encoded[i] = key ^ plain[i];
            key = key.wrapping_add(increment);
            increment = increment.wrapping_add(0x10);
        }
        unsafe {
            let result = Fn00417010(encoded.as_mut_ptr());
            let decoded = core::slice::from_raw_parts(result, 4);
            assert_eq!(decoded, b"Hi!\0");
        }
    }

    #[test]
    fn fn004175e0_increments_stage_and_publishes_route() {
        let mut state = [0u8; 0x40];
        unsafe {
            *(state.as_mut_ptr().add(0x3c) as *mut u32) = 2;
            Fn004175E0(state.as_mut_ptr());
            assert_eq!(*(state.as_ptr().add(0x3c) as *const u32), 3);
            let tableBase =
                core::ptr::addr_of_mut!(g_GuiStageRouteRecords474788) as *mut u8;
            assert_eq!(
                crate::Gui::g_ScriptViewerStageRoute as usize,
                tableBase as usize + 3 * 0x30
            );

            // Values at 7 are not incremented and publish record 7.
            *(state.as_mut_ptr().add(0x3c) as *mut u32) = 7;
            Fn004175E0(state.as_mut_ptr());
            assert_eq!(*(state.as_ptr().add(0x3c) as *const u32), 7);
            assert_eq!(
                crate::Gui::g_ScriptViewerStageRoute as usize,
                tableBase as usize + 7 * 0x30
            );
            crate::Gui::g_ScriptViewerStageRoute = core::ptr::null_mut();
        }
    }
}
