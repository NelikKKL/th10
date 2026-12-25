// Port of InputPolling.hpp + InputPolling.cpp.

use core::ffi::c_void;

use crate::Platform;

// ProductData.asm reserves 184 bytes for g_InputPadDevices (46 pointers).
pub const INPUT_PAD_DEVICE_COUNT: usize = 46;
// The original allocation/count for InputBindingSetView records is unknown;
// only bindingIndex 0 is referenced by the reconstructed game code.
pub const INPUT_BINDING_SET_COUNT: usize = 8;

// Source-model view for the original private single-buffer keyboard fetch.
// An unused receiver can arise from a real nonstatic member; the 256-byte
// output is the register-passed second fastcall argument in EDX.
#[derive(Clone, Copy, Default)]
pub struct InputKeyboardSnapshotView;

// Complete observed 0x6A record, separate from the older partial FrontEnd view.
// All members are words; no inferred packing or replacement global is needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputBindingSetView {
    pub current: u16,
    pub previous: u16,
    pub repeated: u16,
    pub pressed: u16,
    pub released: u16,
    pub holdCounters: [u16; 16],
    pub unknown02A: u16,
    pub previousRaw: u16,
    pub previousHeld: u16,
    pub repeatFlags: u16,
    pub frameMask032: u16,
    pub frameMask034: u16,
    pub unknown036: u16,
    pub repeatCounters: [u16; 16],
    pub controllerMappings: [i16; 9],
}

impl InputBindingSetView {
    pub const fn new() -> Self {
        Self {
            current: 0,
            previous: 0,
            repeated: 0,
            pressed: 0,
            released: 0,
            holdCounters: [0; 16],
            unknown02A: 0,
            previousRaw: 0,
            previousHeld: 0,
            repeatFlags: 0,
            frameMask032: 0,
            frameMask034: 0,
            unknown036: 0,
            repeatCounters: [0; 16],
            controllerMappings: [0; 9],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputJoystickInfoView {
    pub size: u32,
    pub flags: u32,
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub r: u32,
    pub u: u32,
    pub v: u32,
    pub buttons: u32,
    pub buttonNumber: u32,
    pub pov: u32,
    pub reserved1: u32,
    pub reserved2: u32,
}

impl InputJoystickInfoView {
    pub const fn new() -> Self {
        Self {
            size: 0,
            flags: 0,
            x: 0,
            y: 0,
            z: 0,
            r: 0,
            u: 0,
            v: 0,
            buttons: 0,
            buttonNumber: 0,
            pov: 0,
            reserved1: 0,
            reserved2: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputJoystickCapsView {
    pub manufacturer: u16,
    pub product: u16,
    pub name: [u8; 32],
    pub xMin: u32,
    pub xMax: u32,
    pub yMin: u32,
    pub yMax: u32,
    pub zMin: u32,
    pub zMax: u32,
    pub buttonCount: u32,
    pub periodMin: u32,
    pub periodMax: u32,
    pub rMin: u32,
    pub rMax: u32,
    pub uMin: u32,
    pub uMax: u32,
    pub vMin: u32,
    pub vMax: u32,
    pub flags: u32,
    pub maxAxes: u32,
    pub axes: u32,
    pub maxButtons: u32,
    pub registryKey: [u8; 32],
    pub driver: [u8; 260],
}

impl InputJoystickCapsView {
    pub const fn new() -> Self {
        Self {
            manufacturer: 0,
            product: 0,
            name: [0; 32],
            xMin: 0,
            xMax: 0,
            yMin: 0,
            yMax: 0,
            zMin: 0,
            zMax: 0,
            buttonCount: 0,
            periodMin: 0,
            periodMax: 0,
            rMin: 0,
            rMax: 0,
            uMin: 0,
            uMax: 0,
            vMin: 0,
            vMax: 0,
            flags: 0,
            maxAxes: 0,
            axes: 0,
            maxButtons: 0,
            registryKey: [0; 32],
            driver: [0; 260],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputDirectJoystickStateView {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub rx: i32,
    pub ry: i32,
    pub rz: i32,
    pub sliders: [i32; 2],
    pub pov: [u32; 4],
    pub buttons: [i8; 128],
    pub velocity: [i32; 8],
    pub acceleration: [i32; 8],
    pub force: [i32; 8],
}

impl InputDirectJoystickStateView {
    pub const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            z: 0,
            rx: 0,
            ry: 0,
            rz: 0,
            sliders: [0; 2],
            pov: [0; 4],
            buttons: [0; 128],
            velocity: [0; 8],
            acceleration: [0; 8],
            force: [0; 8],
        }
    }
}

pub type InputAcquireFn = unsafe extern "system" fn(*mut InputDeviceView) -> i32;
pub type InputGetDeviceStateFn =
    unsafe extern "system" fn(*mut InputDeviceView, u32, *mut c_void) -> i32;
pub type InputPollFn = unsafe extern "system" fn(*mut InputDeviceView) -> i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputDeviceVtableView {
    pub slots00To18: [*mut c_void; 7],
    pub Acquire: Option<InputAcquireFn>,
    pub Unacquire: *mut c_void,
    pub GetDeviceState: Option<InputGetDeviceStateFn>,
    pub slots28To60: [*mut c_void; 15],
    pub Poll: Option<InputPollFn>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputDeviceView {
    pub vtable: *mut InputDeviceVtableView,
}

pub static mut g_InputSupervisorFlags: u32 = 0;
pub static mut g_InputEnabled: i32 = 0;
pub static mut g_InputKeyboardDevice: *mut InputDeviceView = core::ptr::null_mut();
pub static mut g_InputPadDevices: [*mut InputDeviceView; INPUT_PAD_DEVICE_COUNT] =
    [core::ptr::null_mut(); INPUT_PAD_DEVICE_COUNT];
pub static mut g_InputJoystickCaps: [InputJoystickCapsView; 2] =
    [InputJoystickCapsView::new(); 2];
pub static mut g_InputJoystickXThreshold: i16 = 0;
pub static mut g_InputJoystickYThreshold: i16 = 0;
pub static mut g_InputJoystickButtons: [i8; 128] = [0; 128];
pub static mut g_InputBindingSets: [InputBindingSetView; INPUT_BINDING_SET_COUNT] =
    [InputBindingSetView::new(); INPUT_BINDING_SET_COUNT];

// C++ stores the binding records starting at &g_FrontEndInput and reaches them
// through reinterpret_cast<InputBindingSetView *>(&g_FrontEndInput) + index.
// Rust keeps them in a proper array; binding 0 shares its fields with
// g_FrontEndInput and is synchronized around PollInputFrame.
pub fn InputBindingSetPtr(bindingIndex: i32) -> *mut InputBindingSetView {
    let index = if bindingIndex >= 0 && (bindingIndex as usize) < INPUT_BINDING_SET_COUNT {
        bindingIndex as usize
    } else {
        0
    };
    unsafe { (core::ptr::addr_of_mut!(g_InputBindingSets) as *mut InputBindingSetView).add(index) }
}

pub fn GetInputBindingSet(bindingIndex: i32) -> &'static mut InputBindingSetView {
    unsafe { &mut *InputBindingSetPtr(bindingIndex) }
}

pub fn GetInputPadDevice(padIndex: i32) -> *mut InputDeviceView {
    if padIndex < 0 || (padIndex as usize) >= INPUT_PAD_DEVICE_COUNT {
        return core::ptr::null_mut();
    }
    unsafe { *core::ptr::addr_of!(g_InputPadDevices[padIndex as usize]) }
}

pub fn SyncFrontEndInputToBindingSet(bindingIndex: i32) {
    if bindingIndex != 0 {
        return;
    }
    unsafe {
        let front = &*core::ptr::addr_of!(crate::InputState::g_FrontEndInput);
        let binding = &mut *InputBindingSetPtr(0);
        binding.current = front.raw();
        binding.previous = front.previous();
        binding.repeated = front.repeated;
        binding.pressed = front.pressed;
        binding.released = (front.mask008 & 0xffff) as u16;
        binding.holdCounters[0] = (front.mask008 >> 16) as u16;
        let mut i = 0usize;
        while i < 15 {
            let offset = i * 2;
            binding.holdCounters[i + 1] =
                u16::from_le_bytes([front.unknown00C[offset], front.unknown00C[offset + 1]]);
            i += 1;
        }
        binding.unknown02A = front.replayHoldCounter;
        binding.previousRaw = front.previousRaw;
        binding.previousHeld = front.previousHeld;
        binding.repeatFlags = front.repeatFlags;
        binding.frameMask032 = front.frameMask032;
        binding.frameMask034 = front.frameMask034;
        binding.unknown036 = front.unknown036;
        binding.repeatCounters = front.repeatCounters;
    }
}

pub fn SyncBindingSetToFrontEndInput(bindingIndex: i32) {
    if bindingIndex != 0 {
        return;
    }
    unsafe {
        let front = &mut *core::ptr::addr_of_mut!(crate::InputState::g_FrontEndInput);
        let binding = &*InputBindingSetPtr(0);
        front.set_raw(binding.current);
        front.set_previous(binding.previous);
        front.repeated = binding.repeated;
        front.pressed = binding.pressed;
        front.mask008 = ((binding.holdCounters[0] as u32) << 16) | (binding.released as u32);
        let mut i = 0usize;
        while i < 15 {
            let offset = i * 2;
            let bytes = binding.holdCounters[i + 1].to_le_bytes();
            front.unknown00C[offset] = bytes[0];
            front.unknown00C[offset + 1] = bytes[1];
            i += 1;
        }
        front.replayHoldCounter = binding.unknown02A;
        front.previousRaw = binding.previousRaw;
        front.previousHeld = binding.previousHeld;
        front.repeatFlags = binding.repeatFlags;
        front.frameMask032 = binding.frameMask032;
        front.frameMask034 = binding.frameMask034;
        front.unknown036 = binding.unknown036;
        front.repeatCounters = binding.repeatCounters;
        // ProductData aliases: g_PlayerInputBits / g_GuiInputCurrent hold
        // the merged held button bits; g_GuiInputEdges holds pressed edges.
        crate::Player::g_PlayerInputBits = binding.current as u32;
        crate::Gui::g_GuiInputCurrent = binding.current as u32;
        crate::Gui::g_GuiInputEdges = binding.pressed as u32;
    }
}

fn MergeWinMmButton(out: &mut u16, button: i16, action: u16, buttons: u32) -> u32 {
    if button < 0 {
        return 0;
    }
    // Retail VC7.1 emits SHL EAX, CL, whose native count uses CL's low five
    // bits. wrapping_shl on u32 reproduces that masking on every target.
    let mask = 1u32.wrapping_shl(button as u32);
    let value = if (buttons & mask) != 0 { action } else { 0 };
    *out |= value;
    value as u32
}

fn MergeDirectButton(out: &mut u16, button: i16, action: u16, buttons: &[i8]) -> u32 {
    if button < 0 {
        return 0;
    }
    let index = button as usize;
    if index >= buttons.len() {
        return 0;
    }
    let pressed = ((buttons[index] as u8) & 0x80) != 0;
    let value = if pressed { action } else { 0 };
    *out |= value;
    value as u32
}

// Target 44A190: the actual PollInputFrame caller permits LTCG to lower the
// mask to ECX while retaining two stack arguments and RET8.
pub fn MergeJoystickInput(mut buttons: u16, bindingIndex: i32, padIndex: i32) -> u16 {
    let mappings = unsafe { (*InputBindingSetPtr(bindingIndex)).controllerMappings };
    if (unsafe { g_InputSupervisorFlags } & 0x400) == 0 {
        let mut info = InputJoystickInfoView::new();
        info.size = core::mem::size_of::<InputJoystickInfoView>() as u32;
        info.flags = 0xff;
        let id = if padIndex != 0 { 1u32 } else { 0u32 };
        if Platform::joyGetPosEx(id, &mut info) != 0 {
            return buttons;
        }
        MergeWinMmButton(&mut buttons, mappings[0], 1, info.buttons);
        MergeWinMmButton(&mut buttons, mappings[1], 2, info.buttons);
        MergeWinMmButton(&mut buttons, mappings[3], 8, info.buttons);
        MergeWinMmButton(&mut buttons, mappings[2], 4, info.buttons);
        MergeWinMmButton(&mut buttons, mappings[8], 0x100, info.buttons);

        if padIndex < 0 || (padIndex as usize) >= 2 {
            return buttons;
        }
        let caps = unsafe {
            &*((core::ptr::addr_of!(g_InputJoystickCaps) as *const InputJoystickCapsView)
                .add(padIndex as usize))
        };
        let deadzone = caps.xMax.wrapping_sub(caps.xMin) / 4;
        let centerX = caps.xMin.wrapping_add(caps.xMax) / 2;
        buttons |= if info.x > centerX.wrapping_add(deadzone) { 0x80 } else { 0 };
        buttons |= if info.x < centerX.wrapping_sub(deadzone) { 0x40 } else { 0 };

        let deadzone = caps.yMin.wrapping_sub(caps.yMax).wrapping_neg() / 4;
        let centerY = caps.yMin.wrapping_add(caps.yMax) / 2;
        buttons |= if centerY.wrapping_add(deadzone) < info.y { 0x20 } else { 0 };
        buttons |= if info.y < centerY.wrapping_sub(deadzone) { 0x10 } else { 0 };
        return buttons;
    }

    unsafe {
        let device = GetInputPadDevice(padIndex);
        if device.is_null() {
            return buttons;
        }
        let vtable = (*device).vtable;
        if vtable.is_null() {
            return buttons;
        }
        let poll_result = match (*vtable).Poll {
            Some(poll) => poll(device),
            None => return buttons,
        };
        if poll_result < 0 {
            let acquire = (*vtable).Acquire;
            let mut retries = 0;
            let mut result = match acquire {
                Some(acquire) => acquire(device),
                None => return buttons,
            };
            while result == (0x8007_001eu32 as i32) {
                result = match acquire {
                    Some(acquire) => acquire(device),
                    None => return buttons,
                };
                retries += 1;
                if retries >= 400 {
                    return buttons;
                }
            }
            return buttons;
        }
        let mut state = InputDirectJoystickStateView::new();
        let result = match (*vtable).GetDeviceState {
            Some(get_state) => get_state(
                device,
                core::mem::size_of::<InputDirectJoystickStateView>() as u32,
                &mut state as *mut InputDirectJoystickStateView as *mut c_void,
            ),
            None => return buttons,
        };
        if result < 0 {
            return buttons;
        }
        MergeDirectButton(&mut buttons, mappings[0], 1, &state.buttons);
        MergeDirectButton(&mut buttons, mappings[1], 2, &state.buttons);
        MergeDirectButton(&mut buttons, mappings[3], 8, &state.buttons);
        MergeDirectButton(&mut buttons, mappings[2], 4, &state.buttons);
        MergeDirectButton(&mut buttons, mappings[8], 0x100, &state.buttons);
        let xThreshold = g_InputJoystickXThreshold as i32;
        let yThreshold = g_InputJoystickYThreshold as i32;
        buttons |= if state.x < -xThreshold { 0x40 } else { 0 };
        buttons |= if state.y < -yThreshold { 0x10 } else { 0 };
        buttons |= if state.x > xThreshold { 0x80 } else { 0 };
        buttons |= if state.y > yThreshold { 0x20 } else { 0 };
        buttons
    }
}

// Target 44A4E0: caller-visible scratch buttons. The DirectInput record is
// deliberately uninitialized in the original and its GetDeviceState result is
// unchecked; the Rust port zeroes the record so a failed read yields zeroes
// instead of uninitialized memory.
pub fn FrontEndGetControllerState(padIndex: i32) -> &'static [i8; 128] {
    unsafe {
        let buttons_ptr = core::ptr::addr_of_mut!(g_InputJoystickButtons);
        let mut i = 0usize;
        while i < 128 {
            (*buttons_ptr)[i] = 0;
            i += 1;
        }
        if (g_InputSupervisorFlags & 0x400) == 0 {
            let mut info = InputJoystickInfoView::new();
            info.size = core::mem::size_of::<InputJoystickInfoView>() as u32;
            info.flags = 0xff;
            if Platform::joyGetPosEx(0, &mut info) == 0 {
                let mut bit = 0u32;
                loop {
                    if (info.buttons & 1) != 0 {
                        (*buttons_ptr)[bit as usize] = 0x80u8 as i8;
                    }
                    bit += 1;
                    info.buttons >>= 1;
                    if bit >= 32 {
                        break;
                    }
                }
            }
        } else {
            let device = GetInputPadDevice(padIndex);
            if !device.is_null() {
                let vtable = (*device).vtable;
                if !vtable.is_null() {
                    let poll_result = match (*vtable).Poll {
                        Some(poll) => poll(device),
                        None => 0,
                    };
                    if poll_result < 0 {
                        let acquire = (*vtable).Acquire;
                        let mut retries = 0;
                        let mut result = match acquire {
                            Some(acquire) => acquire(device),
                            None => 0,
                        };
                        while result == (0x8007_001eu32 as i32) {
                            result = match acquire {
                                Some(acquire) => acquire(device),
                                None => 0,
                            };
                            retries += 1;
                            if retries >= 400 {
                                break;
                            }
                        }
                    } else {
                        let mut state = InputDirectJoystickStateView::new();
                        if let Some(get_state) = (*vtable).GetDeviceState {
                            get_state(
                                device,
                                core::mem::size_of::<InputDirectJoystickStateView>() as u32,
                                &mut state as *mut InputDirectJoystickStateView as *mut c_void,
                            );
                        }
                        let mut i = 0usize;
                        while i < 128 {
                            (*buttons_ptr)[i] = state.buttons[i];
                            i += 1;
                        }
                    }
                }
            }
        }
        &*core::ptr::addr_of!(g_InputJoystickButtons)
    }
}

// Target 44A5F0: keyboard state plus joystick merge, followed by the gameplay
// counters at A. This differs from the separate debug-repeat counters at 38.
pub fn PollInputFrame(bindingIndex: i32) -> u16 {
    SyncFrontEndInputToBindingSet(bindingIndex);
    let mut mask: u16 = 0;
    if unsafe { g_InputEnabled } != 0 {
        if (unsafe { g_InputSupervisorFlags } & 0x200) == 0 {
            let mut state = [0u8; 256];
            Platform::GetKeyboardState(&mut state);
            let mut keys: u8 = 0;
            keys = (keys >> 1) | (state[0x5a] & 0x80);
            keys = (keys >> 1) | (state[0x58] & 0x80);
            keys = (keys >> 1) | (state[0x10] & 0x80);
            keys = (keys >> 1) | (state[0x1b] & 0x80);
            keys = (keys >> 1) | ((state[0x26] | state[0x68]) & 0x80);
            keys = (keys >> 1) | ((state[0x28] | state[0x62]) & 0x80);
            keys = (keys >> 1) | ((state[0x25] | state[0x64]) & 0x80);
            keys = (keys >> 1) | ((state[0x27] | state[0x66]) & 0x80);
            let mut extra: u16 = (state[0x52] & 0x80) as u16;
            extra = (extra << 1) | ((state[0x44] & 0x80) as u16);
            extra = (extra << 1) | ((state[0x0d] & 0x80) as u16);
            extra = (extra << 1) | (((state[0x24] | state[0x50]) & 0x80) as u16);
            extra = (extra << 1) | ((state[0x53] & 0x80) as u16);
            extra = (extra << 1) | ((state[0x51] & 0x80) as u16);
            extra = (extra << 1) | ((state[0x11] & 0x80) as u16);
            mask = (keys as u16) | (extra << 1);
            mask |= if (state[0x69] & 0x80) != 0 { 0x90 } else { 0 };
            mask |= if (state[0x67] & 0x80) != 0 { 0x50 } else { 0 };
            mask |= if (state[0x61] & 0x80) != 0 { 0x60 } else { 0 };
            mask |= if (state[0x63] & 0x80) != 0 { 0xa0 } else { 0 };
        } else {
            let mut state = [0u8; 256];
            let device = unsafe { g_InputKeyboardDevice };
            let mut vtable: *mut InputDeviceVtableView = core::ptr::null_mut();
            let mut result: i32 = -1;
            if !device.is_null() {
                unsafe {
                    vtable = (*device).vtable;
                    if !vtable.is_null() {
                        if let Some(get_state) = (*vtable).GetDeviceState {
                            result = get_state(device, 256, state.as_mut_ptr() as *mut c_void);
                        }
                    }
                }
            }
            mask = 0;
            if result == (0x8007_001eu32 as i32) {
                unsafe {
                    if !vtable.is_null() {
                        if let Some(acquire) = (*vtable).Acquire {
                            acquire(device);
                        }
                    }
                }
            } else if result != 0 {
                unsafe {
                    if !vtable.is_null() {
                        if let Some(acquire) = (*vtable).Acquire {
                            acquire(device);
                        }
                    }
                }
            } else {
                let mut keys: u8 = 0;
                keys = (keys >> 1) | (state[0x2c] & 0x80);
                keys = (keys >> 1) | (state[0x2d] & 0x80);
                keys = (keys >> 1) | (state[0x2a] & 0x80);
                keys = (keys >> 1) | (state[0x01] & 0x80);
                keys = (keys >> 1) | ((state[0xc8] | state[0x48]) & 0x80);
                keys = (keys >> 1) | ((state[0xd0] | state[0x50]) & 0x80);
                keys = (keys >> 1) | ((state[0xcb] | state[0x4b]) & 0x80);
                keys = (keys >> 1) | ((state[0xcd] | state[0x4d]) & 0x80);
                let mut extra: u16 = (state[0x13] & 0x80) as u16;
                extra = (extra << 1) | ((state[0x20] & 0x80) as u16);
                extra = (extra << 1) | ((state[0x1c] & 0x80) as u16);
                extra = (extra << 1) | (((state[0xc7] | state[0x19]) & 0x80) as u16);
                extra = (extra << 1) | ((state[0x1f] & 0x80) as u16);
                extra = (extra << 1) | ((state[0x10] & 0x80) as u16);
                extra = (extra << 1) | ((state[0x1d] & 0x80) as u16);
                mask = (keys as u16) | (extra << 1);
                mask |= if (state[0x49] & 0x80) != 0 { 0x90 } else { 0 };
                mask |= if (state[0x47] & 0x80) != 0 { 0x50 } else { 0 };
                mask |= if (state[0x4f] & 0x80) != 0 { 0x60 } else { 0 };
                mask |= if (state[0x51] & 0x80) != 0 { 0xa0 } else { 0 };
            }
        }
    }
    let merged = MergeJoystickInput(mask, bindingIndex, 0);
    {
        let binding = unsafe { &mut *InputBindingSetPtr(bindingIndex) };
        binding.previous = binding.current;
        binding.current = merged;
        let mut repeat: u16 = 1;
        let mut bits = merged;
        binding.repeated = 0;
        for index in 0..16 {
            if (bits & 1) != 0 {
                binding.holdCounters[index] = binding.holdCounters[index].wrapping_add(1);
                if binding.holdCounters[index] >= 26 {
                    binding.repeated |= repeat;
                    binding.holdCounters[index] = binding.holdCounters[index].wrapping_sub(8);
                }
            } else {
                binding.holdCounters[index] = 0;
            }
            bits >>= 1;
            repeat <<= 1;
        }
        let current = binding.current;
        let changed = current ^ binding.previous;
        binding.pressed = changed & current;
        binding.released = changed & !current;
    }
    SyncBindingSetToFrontEndInput(bindingIndex);
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Platform::g_PlatformTestLock;

    fn reset_input_state() {
        unsafe {
            g_InputSupervisorFlags = 0;
            g_InputEnabled = 0;
            g_InputKeyboardDevice = core::ptr::null_mut();
            g_InputPadDevices = [core::ptr::null_mut(); INPUT_PAD_DEVICE_COUNT];
            g_InputBindingSets = [InputBindingSetView::new(); INPUT_BINDING_SET_COUNT];
            g_InputJoystickXThreshold = 0;
            g_InputJoystickYThreshold = 0;
            g_InputJoystickButtons = [0; 128];
            *core::ptr::addr_of_mut!(crate::InputState::g_FrontEndInput) =
                crate::InputState::FrontEndInputView::new();
        }
        Platform::clear_keyboard_state();
    }

    #[test]
    fn input_polling_empty_press_release_and_repeat() {
        let _guard = g_PlatformTestLock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        reset_input_state();

        // Empty input: nothing pressed/released/repeated.
        assert_eq!(PollInputFrame(0), 0);
        {
            let binding = GetInputBindingSet(0);
            assert_eq!(binding.current, 0);
            assert_eq!(binding.previous, 0);
            assert_eq!(binding.pressed, 0);
            assert_eq!(binding.released, 0);
            assert_eq!(binding.repeated, 0);
        }

        // With no WinMM joystick the merge leaves buttons untouched and the
        // controller-state buffer is zeroed.
        assert_eq!(MergeJoystickInput(0x1234, 0, 0), 0x1234);
        let controller = FrontEndGetControllerState(0);
        assert!(controller.iter().all(|&button| button == 0));

        // Keyboard snapshot with input disabled returns 0 and zeroes the buffer.
        let mut snapshot = [0xffu8; 256];
        let mut keyboard = InputKeyboardSnapshotView;
        assert_eq!(keyboard.ReadKeyboardState(&mut snapshot), 0);
        assert_eq!(snapshot, [0u8; 256]);

        // Enable keyboard polling and press a mapped key (0x69 -> mask 0x90).
        unsafe {
            g_InputEnabled = 1;
            g_InputSupervisorFlags = 0;
        }
        let mut keys = [0u8; 256];
        keys[0x69] = 0x80;
        Platform::set_keyboard_state_raw(&keys);

        // Snapshot now copies the platform keyboard state and returns 0.
        let mut snapshot = [0u8; 256];
        assert_eq!(keyboard.ReadKeyboardState(&mut snapshot), 0);
        assert_eq!(snapshot[0x69], 0x80);

        // First frame: pressed.
        assert_eq!(PollInputFrame(0), 0x90);
        {
            let binding = GetInputBindingSet(0);
            assert_eq!(binding.current, 0x90);
            assert_eq!(binding.previous, 0);
            assert_eq!(binding.pressed, 0x90);
            assert_eq!(binding.released, 0);
            assert_eq!(binding.repeated, 0);
        }
        // g_FrontEndInput mirrors binding 0.
        unsafe {
            let front = &*core::ptr::addr_of!(crate::InputState::g_FrontEndInput);
            assert_eq!(front.raw(), 0x90);
            assert_eq!(front.previous(), 0);
            assert_eq!(front.pressed, 0x90);
            assert_eq!(front.repeated, 0);
            assert_eq!((front.mask008 & 0xffff) as u16, 0);
        }

        // Hold for 24 more frames (frame 25): no repeat yet.
        for _ in 0..24 {
            assert_eq!(PollInputFrame(0), 0x90);
        }
        {
            let binding = GetInputBindingSet(0);
            assert_eq!(binding.repeated, 0);
            assert_eq!(binding.pressed, 0);
            assert_eq!(binding.released, 0);
            assert_eq!(binding.holdCounters[4], 25);
            assert_eq!(binding.holdCounters[7], 25);
        }
        // Frame 26 reaches the repeat threshold.
        assert_eq!(PollInputFrame(0), 0x90);
        {
            let binding = GetInputBindingSet(0);
            assert_eq!(binding.repeated, 0x90);
            assert_eq!(binding.holdCounters[4], 18);
            assert_eq!(binding.holdCounters[7], 18);
        }
        unsafe {
            let front = &*core::ptr::addr_of!(crate::InputState::g_FrontEndInput);
            assert_eq!(front.repeated, 0x90);
        }

        // Release: released = previous current, pressed/repeated clear.
        Platform::set_keyboard_state_raw(&[0u8; 256]);
        assert_eq!(PollInputFrame(0), 0);
        {
            let binding = GetInputBindingSet(0);
            assert_eq!(binding.current, 0);
            assert_eq!(binding.previous, 0x90);
            assert_eq!(binding.pressed, 0);
            assert_eq!(binding.released, 0x90);
            assert_eq!(binding.repeated, 0);
        }
        unsafe {
            let front = &*core::ptr::addr_of!(crate::InputState::g_FrontEndInput);
            assert_eq!(front.raw(), 0);
            assert_eq!(front.previous(), 0x90);
            assert_eq!(front.pressed, 0);
            assert_eq!((front.mask008 & 0xffff) as u16, 0x90);
        }

        reset_input_state();
    }
}
