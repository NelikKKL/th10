// Port of StageScript.hpp + StageScript.cpp.
//
// Partial STD-stage views recovered from the script/update owners. Unnamed
// storage and the global camera aggregate retain unresolved ownership; the two
// published camera states live in StageCameraDefaults.rs.
//
// Layout note: StageScriptView embeds AnmVmView and pointer fields, so the
// native 32-bit offsets (checked in StageScript.hpp) are only asserted under
// cfg(target_pointer_width = "32") (wasm32 / x86). Pointer-free structs are
// checked unconditionally.

use crate::AnmManager::{
    CalculateAnmInterpolation, AnmColorView, AnmFloat3View, AnmLoadedView, AnmMatrixView,
    AnmRenderManagerView, AnmVmFloat3InterpolationView, AnmVmTimerView, AnmVmView, AnmViewportView,
    ANM_INTERPOLATION_ACCELERATE, ANM_INTERPOLATION_ADD, ANM_INTERPOLATION_HERMITE,
};
use crate::Chain::ChainElem;

// StageResetPublishedCameras is declared in StageScript.hpp and defined in
// StageCameraDefaults.cpp; re-export the owner so callers see the header name.
pub use crate::StageCameraDefaults::{g_StagePublishedCamera, StageResetPublishedCameras};

// ---------------------------------------------------------------------------
// Stage instruction / fog / camera / object views
// ---------------------------------------------------------------------------

// union { int integers[11]; float reals[11]; } args;
#[repr(C)]
#[derive(Clone, Copy)]
pub union StageInstructionArgsView {
    pub integers: [i32; 11],
    pub reals: [f32; 11],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageInstructionView {
    pub time: i32,
    pub opcode: i16,
    pub byteSize: i16,
    pub args: StageInstructionArgsView,
}

// Truncating float-to-int conversion matching the x86 cvttss2si behaviour of
// static_cast<int> in the original packed-color byte stores: NaN and
// out-of-range values become INT_MIN instead of Rust's saturating cast.
fn StageTruncateFloatToInt(value: f32) -> i32 {
    let truncated = value.trunc();
    if truncated.is_nan()
        || truncated >= 2147483648.0f32
        || truncated < -2147483648.0f32
    {
        i32::MIN
    } else {
        truncated as i32
    }
}

// Six float channels plus a derived packed-color dword, not seven independent
// floats. The C++ anonymous union { unsigned int color; AnmColorView
// packedColor; } is modelled with `color` as the stored field and
// packedColor()/set_packedColor() accessors (same pattern as AnmColorView
// aliases in AnmManager.rs).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageFogView {
    pub start: f32,
    pub end: f32,
    pub blue: f32,
    pub green: f32,
    pub red: f32,
    pub alpha: f32,
    pub color: u32,
}

impl StageFogView {
    // C++ default constructor is empty (fields undefined); zeroed() is the
    // deterministic placeholder for statics/tests.
    pub const fn zeroed() -> Self {
        Self {
            start: 0.0,
            end: 0.0,
            blue: 0.0,
            green: 0.0,
            red: 0.0,
            alpha: 0.0,
            color: 0,
        }
    }

    // Target 0x00405040: StageFogView(start, end, blue, green, red, alpha).
    pub fn new(start: f32, end: f32, blue: f32, green: f32, red: f32, alpha: f32) -> Self {
        let mut fog = Self::zeroed();
        fog.Set(start, end, blue, green, red, alpha);
        fog
    }

    // Initialize the six channels and their derived packed color in place.
    // Packed bytes use truncating integer conversion, not saturating color
    // conversion.
    pub fn Set(&mut self, start: f32, end: f32, blue: f32, green: f32, red: f32, alpha: f32) {
        self.start = start;
        self.end = end;
        self.blue = blue;
        self.green = green;
        self.red = red;
        self.alpha = alpha;
        let blueByte = StageTruncateFloatToInt(blue) as u8;
        let greenByte = StageTruncateFloatToInt(green) as u8;
        let redByte = StageTruncateFloatToInt(red) as u8;
        let alphaByte = StageTruncateFloatToInt(alpha) as u8;
        self.color = u32::from_le_bytes([blueByte, greenByte, redByte, alphaByte]);
    }

    // C++ union alias: packedColor at offset 0x18.
    pub fn packedColor(&self) -> AnmColorView {
        AnmColorView::from_value(self.color)
    }

    pub fn set_packedColor(&mut self, value: AnmColorView) {
        self.color = value.raw();
    }

    pub fn SubtractTo<'a>(
        &self,
        output: &'a mut StageFogView,
        other: &StageFogView,
    ) -> &'a mut StageFogView {
        output.Set(
            self.start - other.start,
            self.end - other.end,
            self.blue - other.blue,
            self.green - other.green,
            self.red - other.red,
            self.alpha - other.alpha,
        );
        output
    }

    pub fn AddTo<'a>(
        &self,
        output: &'a mut StageFogView,
        other: &StageFogView,
    ) -> &'a mut StageFogView {
        output.Set(
            self.start + other.start,
            self.end + other.end,
            self.blue + other.blue,
            self.green + other.green,
            self.red + other.red,
            self.alpha + other.alpha,
        );
        output
    }

    pub fn ScaleTo<'a>(
        &self,
        output: &'a mut StageFogView,
        scale: f32,
    ) -> &'a mut StageFogView {
        output.Set(
            self.start * scale,
            self.end * scale,
            self.blue * scale,
            self.green * scale,
            self.red * scale,
            self.alpha * scale,
        );
        output
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageFogInterpolationView {
    pub initial: StageFogView,
    pub r#final: StageFogView,
    pub initialTangent: StageFogView,
    pub finalTangent: StageFogView,
    pub timer: AnmVmTimerView,
    pub duration: i32,
    pub mode: i32,
}

impl StageFogInterpolationView {
    // Target 0x004049A0. Positive durations tick before completion; additive
    // mode 7 returns its accumulated initial value on completion, other modes
    // return final. Zero/negative-duration arithmetic retains the original
    // unchecked semantics. Each arithmetic step repacks the truncating low
    // color bytes with no clamp, exactly like StageFogView::Set.
    pub fn Evaluate(&mut self, output: *mut StageFogView) -> *mut StageFogView {
        unsafe {
            if self.duration > 0 {
                self.timer.Tick();
                if self.timer.current >= self.duration {
                    self.timer.SetCurrent(self.duration);
                    self.duration = 0;
                    if self.mode != ANM_INTERPOLATION_ADD {
                        *output = self.r#final;
                        return output;
                    }
                    *output = self.initial;
                    return output;
                }
            }

            if self.mode == ANM_INTERPOLATION_ADD {
                let snapshot = self.initial;
                let mut accumulated = StageFogView::zeroed();
                snapshot.AddTo(&mut accumulated, &self.r#final);
                self.initial = accumulated;
                *output = self.initial;
                return output;
            }

            if self.mode == ANM_INTERPOLATION_ACCELERATE {
                let snapshot = self.initial;
                let mut newInitial = StageFogView::zeroed();
                snapshot.AddTo(&mut newInitial, &self.finalTangent);
                self.initial = newInitial;
                let tangentSnapshot = self.finalTangent;
                let mut newTangent = StageFogView::zeroed();
                tangentSnapshot.AddTo(&mut newTangent, &self.r#final);
                self.finalTangent = newTangent;
                *output = self.initial;
                return output;
            }

            if self.mode == ANM_INTERPOLATION_HERMITE {
                let value = self.timer.subframe / self.duration as f32;
                let twice = value + value;
                let minusOne = value - 1.0f32;
                let initialWeight = (1.0f32 + twice) * minusOne * minusOne;
                let finalWeight = (3.0f32 - twice) * value * value;
                let initialTangentWeight =
                    (1.0f32 - value) * (1.0f32 - value) * value;
                let finalTangentWeight = minusOne * value * value;

                // Four Hermite terms and their three successive sums, keeping
                // the Set/repack order of the original chain.
                let mut scaledInitial = StageFogView::zeroed();
                self.initial.ScaleTo(&mut scaledInitial, initialWeight);
                let mut scaledFinal = StageFogView::zeroed();
                self.r#final.ScaleTo(&mut scaledFinal, finalWeight);
                let mut sum = StageFogView::zeroed();
                scaledInitial.AddTo(&mut sum, &scaledFinal);

                let mut scaledInitialTangent = StageFogView::zeroed();
                self.initialTangent
                    .ScaleTo(&mut scaledInitialTangent, initialTangentWeight);
                let mut sumWithInitialTangent = StageFogView::zeroed();
                sum.AddTo(&mut sumWithInitialTangent, &scaledInitialTangent);

                let mut scaledFinalTangent = StageFogView::zeroed();
                self.finalTangent
                    .ScaleTo(&mut scaledFinalTangent, finalTangentWeight);
                let mut result = StageFogView::zeroed();
                sumWithInitialTangent.AddTo(&mut result, &scaledFinalTangent);

                *output = result;
                return output;
            }

            let value = CalculateAnmInterpolation(
                self.mode,
                self.timer.subframe,
                self.duration as f32,
            );
            let mut difference = StageFogView::zeroed();
            self.r#final.SubtractTo(&mut difference, &self.initial);
            let mut scaled = StageFogView::zeroed();
            difference.ScaleTo(&mut scaled, value);
            let mut result = StageFogView::zeroed();
            scaled.AddTo(&mut result, &self.initial);
            *output = result;
            output
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageCameraStateView {
    pub position: AnmFloat3View,
    pub direction: AnmFloat3View,
    pub up: AnmFloat3View,
    pub normalizedDirection: AnmFloat3View,
    pub cameraRight: AnmFloat3View,
    pub rockingOffset: AnmFloat3View,
    pub value048: f32,
    pub viewMatrix: AnmMatrixView,
    pub projectionMatrix: AnmMatrixView,
    pub viewport: AnmViewportView,
    pub unknown0E4: u32,
    pub value0E8: f32,
    pub value0EC: f32,
    pub positionDelta: AnmFloat3View,
    pub fog: StageFogView,
}

impl StageCameraStateView {
    pub const fn new() -> Self {
        Self {
            position: AnmFloat3View::new(),
            direction: AnmFloat3View::new(),
            up: AnmFloat3View::new(),
            normalizedDirection: AnmFloat3View::new(),
            cameraRight: AnmFloat3View::new(),
            rockingOffset: AnmFloat3View::new(),
            value048: 0.0,
            viewMatrix: AnmMatrixView::new(),
            projectionMatrix: AnmMatrixView::new(),
            viewport: AnmViewportView::new(),
            unknown0E4: 0,
            value0E8: 0.0,
            value0EC: 0.0,
            positionDelta: AnmFloat3View::new(),
            fog: StageFogView::zeroed(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageObjectPrimitiveView {
    pub r#type: i16,
    pub byteSize: i16,
    pub unknown004: i16,
    pub vmIndex: i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageObjectView {
    pub id: i16,
    pub layer: u8,
    pub flags: u8,
    pub position: AnmFloat3View,
    pub extent: AnmFloat3View,
    pub firstPrimitive: StageObjectPrimitiveView,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageDataHeaderView {
    pub objectCount: i16,
    pub objectVmCount: i16,
    pub instancesOffset: u32,
    pub scriptOffset: u32,
    pub unknown00C: u32,
    pub anmPath: [u8; 0x80],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageInstanceView {
    pub objectIndex: i16,
    pub unknown002: i16,
    pub position: AnmFloat3View,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StageQuadPrimitiveView {
    pub header: StageObjectPrimitiveView,
    pub position: AnmFloat3View,
    pub width: f32,
    pub height: f32,
}

// ---------------------------------------------------------------------------
// StageScriptView
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct StageScriptView {
    pub lifecycleFlags: u32,
    pub unknown004: u32,
    pub updateChain: *mut ChainElem,
    pub earlyDrawChain: *mut ChainElem,
    pub data: *mut StageDataHeaderView,
    pub objects: *mut *mut StageObjectView,
    pub instances: *mut StageInstanceView,
    pub scriptBase: *mut u8,
    pub rockingMode: u8,
    pub unknown021: [u8; 3],
    pub rockingTimer: AnmVmTimerView,
    pub scriptTimer: AnmVmTimerView,
    pub instruction: *mut StageInstructionView,
    pub directionInterpolation: AnmVmFloat3InterpolationView,
    pub positionInterpolation: AnmVmFloat3InterpolationView,
    pub fogInterpolation: StageFogInterpolationView,
    pub unknown174: [u8; 4],
    pub anm: *mut AnmLoadedView,
    pub objectVms: *mut AnmVmView,
    pub scriptVms: [AnmVmView; 8],
    pub cullDistanceSquared: f32,
    pub unknown1EE4: i32,
    pub tint: u32,
    pub auxiliaryActive: i32,
    pub auxiliaryPosition: AnmFloat3View,
    pub auxiliaryDirection: AnmFloat3View,
    pub auxiliaryVms: [AnmVmView; 3],
    pub visibleObjectCount: i32,
    pub culledObjectCount: i32,
    pub drawCount: i32,
    pub flags: u32,
    pub transitionTimer: AnmVmTimerView,
    pub unknown2A30: i32,
    pub frame: i32,
    pub unknown2A38: u32,
    pub unknown2A3C: u32,
    pub lateDrawChain: *mut ChainElem,
    pub originalData: *mut u8,
    pub originalDataSize: i32,
    pub camera: StageCameraStateView,
}

impl StageScriptView {
    // Target 0x00403990. Object/primitive counts, signed sizes and VM indices
    // remain unchecked, as in the target; records terminate at a negative type.
    pub fn UpdateObjectVms(&mut self) -> i32 {
        let this = self as *mut StageScriptView;
        unsafe {
            let objectCount = (*(*this).data).objectCount;
            for index in 0..objectCount {
                let object = *(*this).objects.wrapping_offset(index as isize);
                if ((*object).flags & 1) != 0 {
                    let mut active = 0;
                    let mut primitive =
                        core::ptr::addr_of_mut!((*object).firstPrimitive);
                    while (*primitive).r#type >= 0 {
                        let vm = (*this)
                            .objectVms
                            .wrapping_offset((*primitive).vmIndex as isize);
                        let _ = AnmRenderManagerView::ExecuteScript(vm);
                        if !(*vm).currentInstruction.is_null() {
                            active += 1;
                        }
                        primitive = (primitive as *mut u8)
                            .wrapping_offset((*primitive).byteSize as isize)
                            as *mut StageObjectPrimitiveView;
                    }
                    if active == 0 {
                        (*object).flags &= !1u8;
                    }
                }
            }
        }
        0
    }

    // Real callback 0x00402720 supplies the dispatcher receiver and ANM
    // visibility. The callback's registration/startup graph and global camera
    // storage are open.
    pub fn Update(&mut self) -> i32 {
        let this = self as *mut StageScriptView;
        unsafe {
            if ((*this).flags & 8) != 0
                || (((*this).flags & 4) != 0
                    && (*this).transitionTimer.current >= 60)
            {
                return 1;
            }
            (*this).camera.positionDelta = AnmFloat3View::from_xyz(0.0f32, 0.0f32, 0.0f32);
            (*this).camera.value0E8 = 0.0f32;
            (*this).camera.value0EC = 0.0f32;
            crate::StageDraw::D3DXVec3Normalize(
                core::ptr::addr_of_mut!((*this).camera.normalizedDirection),
                core::ptr::addr_of!((*this).camera.direction),
            );
            (*this).tint = 0x0080_8080u32;
            (*this).UpdateObjectVms();
            StageExecuteScript(this);
            let scriptVms = (*this).scriptVms.as_mut_ptr();
            for i in 0..8 {
                let _ = AnmRenderManagerView::ExecuteScript(scriptVms.add(i));
            }
            if (*this).auxiliaryActive != 0 {
                let savedGameSpeed = crate::AnmManager::g_AnmGameSpeed;
                crate::AnmManager::g_AnmGameSpeed = 1.0f32;
                let auxiliaryVms = (*this).auxiliaryVms.as_mut_ptr();
                let _ = AnmRenderManagerView::ExecuteScript(auxiliaryVms.add(0));
                let _ = AnmRenderManagerView::ExecuteScript(auxiliaryVms.add(1));
                let _ = AnmRenderManagerView::ExecuteScript(auxiliaryVms.add(2));
                crate::AnmManager::g_AnmGameSpeed = savedGameSpeed;
            }
            (*this).auxiliaryActive = 0;
            g_StagePublishedCamera = (*this).camera;
            (*this).frame = (*this).frame.wrapping_add(1);
        }
        1
    }
}

// Target 0x00403C80: code 0x1806 bytes, with a separately audited 15-slot
// table. Opcode 0 yields without consuming the record or ticking the script
// timer; interpolation/rocking still advance. Signed record sizes are not
// repaired.
pub unsafe fn StageExecuteScript(stage: *mut StageScriptView) -> i32 {
    if stage.is_null() {
        return 0;
    }
    let mut skipTimerTick = false;

    loop {
        let instruction = (*stage).instruction;
        if instruction.is_null() {
            break;
        }
        if (*instruction).time > (*stage).scriptTimer.current {
            break;
        }

        let integers = (*instruction).args.integers;
        let values = (*instruction).args.reals;
        let opcode = (*instruction).opcode;
        let byteSize = (*instruction).byteSize;

        match opcode {
            0 => {
                skipTimerTick = true;
                break;
            }
            1 => {
                (*stage).scriptTimer.SetCurrent(integers[1]);
                (*stage).instruction = (*stage)
                    .scriptBase
                    .wrapping_offset(integers[0] as isize)
                    as *mut StageInstructionView;
                continue;
            }
            2 => {
                (*stage).camera.positionDelta = (*stage).camera.position;
                (*stage).camera.position.x = values[0];
                (*stage).camera.position.y = values[1];
                (*stage).camera.position.z = values[2];
                (*stage).camera.positionDelta =
                    (*stage).camera.position - (*stage).camera.positionDelta;
            }
            3 => {
                let finalPosition = AnmFloat3View::from_xyz(values[2], values[3], values[4]);
                let interpolation = core::ptr::addr_of_mut!((*stage).positionInterpolation);
                (*interpolation).duration = integers[0];
                (*interpolation).mode = integers[1];
                (*interpolation).initial = (*stage).camera.position;
                (*interpolation).r#final = finalPosition;
                (*interpolation).timer.SetCurrent(0);
            }
            4 => {
                (*stage).camera.direction.x = values[0];
                (*stage).camera.direction.y = values[1];
                (*stage).camera.direction.z = values[2];
            }
            5 => {
                let finalDirection = AnmFloat3View::from_xyz(values[2], values[3], values[4]);
                let interpolation = core::ptr::addr_of_mut!((*stage).directionInterpolation);
                (*interpolation).duration = integers[0];
                (*interpolation).mode = integers[1];
                (*interpolation).initial = (*stage).camera.direction;
                (*interpolation).r#final = finalDirection;
                (*interpolation).timer.SetCurrent(0);
            }
            6 => {
                (*stage).camera.up.x = values[0];
                (*stage).camera.up.y = values[1];
                (*stage).camera.up.z = values[2];
            }
            7 => {
                (*stage).camera.value048 = values[0];
            }
            8 => {
                (*stage).camera.fog.color = integers[0] as u32;
                let packed = (*stage).camera.fog.packedColor();
                (*stage).camera.fog.blue = packed.blue() as f32;
                (*stage).camera.fog.green = packed.green() as f32;
                (*stage).camera.fog.red = packed.red() as f32;
                (*stage).camera.fog.alpha = packed.alpha() as f32;
                (*stage).camera.fog.start = values[1];
                (*stage).camera.fog.end = values[2];
            }
            9 => {
                let bytes = integers[2].to_le_bytes();
                let finalFog = StageFogView::new(
                    values[3],
                    values[4],
                    bytes[0] as f32,
                    bytes[1] as f32,
                    bytes[2] as f32,
                    bytes[3] as f32,
                );
                (*stage).fogInterpolation.duration = integers[0];
                (*stage).fogInterpolation.mode = integers[1];
                (*stage).fogInterpolation.initial = (*stage).camera.fog;
                (*stage).fogInterpolation.r#final = finalFog;
                (*stage).fogInterpolation.timer.SetCurrent(0);
            }
            10 => {
                let initialTangent = AnmFloat3View::from_xyz(values[2], values[3], values[4]);
                let finalPosition = AnmFloat3View::from_xyz(values[5], values[6], values[7]);
                let finalTangent = AnmFloat3View::from_xyz(values[8], values[9], values[10]);
                let interpolation = core::ptr::addr_of_mut!((*stage).positionInterpolation);
                (*interpolation).duration = integers[0];
                (*interpolation).initial = (*stage).camera.position;
                (*interpolation).initialTangent = initialTangent;
                (*interpolation).r#final = finalPosition;
                (*interpolation).mode = 8;
                (*interpolation).finalTangent = finalTangent;
                (*interpolation).timer.SetCurrent(0);
            }
            11 => {
                let initialTangent = AnmFloat3View::from_xyz(values[2], values[3], values[4]);
                let finalDirection = AnmFloat3View::from_xyz(values[5], values[6], values[7]);
                let finalTangent = AnmFloat3View::from_xyz(values[8], values[9], values[10]);
                let interpolation = core::ptr::addr_of_mut!((*stage).directionInterpolation);
                (*interpolation).duration = integers[0];
                (*interpolation).initial = (*stage).camera.direction;
                (*interpolation).initialTangent = initialTangent;
                (*interpolation).r#final = finalDirection;
                (*interpolation).mode = 8;
                (*interpolation).finalTangent = finalTangent;
                (*interpolation).timer.SetCurrent(0);
            }
            12 => {
                (*stage).rockingMode = integers[0] as u8;
                (*stage).rockingTimer.SetCurrent(0);
            }
            13 => {
                // Target 4923A8 is the maintained Main clear color at +780.
                crate::Main::g_MainSupervisorView.clearColor = integers[0] as u32;
            }
            14 => {
                let scriptVms = (*stage).scriptVms.as_mut_ptr();
                if integers[1] >= 0 {
                    let vm = scriptVms.wrapping_offset(integers[0] as isize);
                    crate::AnmVmStartScript::AnmVmStartScript((*stage).anm, vm, integers[1]);
                } else {
                    let vm = scriptVms.wrapping_offset(integers[0] as isize);
                    (*vm).flags35C &= !1u32;
                }
            }
            _ => {}
        }

        (*stage).instruction = (instruction as *mut u8)
            .wrapping_offset(byteSize as isize)
            as *mut StageInstructionView;
    }

    if !skipTimerTick {
        (*stage).scriptTimer.Tick();
    }

    // updateInterpolations:
    if (*stage).directionInterpolation.duration != 0 {
        let mut value = AnmFloat3View::new();
        let interpolation = core::ptr::addr_of_mut!((*stage).directionInterpolation);
        let result = (*interpolation).Evaluate(&mut value as *mut AnmFloat3View);
        (*stage).camera.direction = *result;
    }
    if (*stage).positionInterpolation.duration != 0 {
        let mut value = AnmFloat3View::new();
        let interpolation = core::ptr::addr_of_mut!((*stage).positionInterpolation);
        let result = (*interpolation).Evaluate(&mut value as *mut AnmFloat3View);
        (*stage).camera.position = *result;
    }
    if (*stage).fogInterpolation.duration != 0 {
        let mut value = StageFogView::zeroed();
        let interpolation = core::ptr::addr_of_mut!((*stage).fogInterpolation);
        let result = (*interpolation).Evaluate(&mut value as *mut StageFogView);
        (*stage).camera.fog = *result;
    }
    if (*stage).rockingMode != 0 {
        match (*stage).rockingMode {
            1 => {
                let timer = core::ptr::addr_of_mut!((*stage).rockingTimer);
                let angle =
                    (*timer).subframe * 0.012271846644580364f32 - 3.1415927410125732f32;
                (*stage).camera.rockingOffset.x = angle.sin() * -100.0f32;
                (*timer).Tick();
                if (*timer).current >= 512 {
                    (*timer).SetCurrent(0);
                }
            }
            _ => {}
        }
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AnmManager::ANM_INTERPOLATION_LINEAR;

    #[test]
    fn stage_view_fixed_sizes_and_offsets() {
        assert_eq!(core::mem::size_of::<StageInstructionView>(), 52);
        assert_eq!(core::mem::offset_of!(StageInstructionView, args), 8);
        assert_eq!(core::mem::size_of::<StageInstructionArgsView>(), 44);

        assert_eq!(core::mem::size_of::<StageFogView>(), 0x1c);
        assert_eq!(core::mem::offset_of!(StageFogView, color), 0x18);
        assert_eq!(core::mem::offset_of!(StageFogView, alpha), 0x14);

        assert_eq!(core::mem::size_of::<StageObjectPrimitiveView>(), 8);
        assert_eq!(core::mem::offset_of!(StageObjectPrimitiveView, byteSize), 2);
        assert_eq!(core::mem::offset_of!(StageObjectPrimitiveView, unknown004), 4);
        assert_eq!(core::mem::offset_of!(StageObjectPrimitiveView, vmIndex), 6);

        assert_eq!(core::mem::size_of::<StageObjectView>(), 0x24);
        assert_eq!(core::mem::offset_of!(StageObjectView, firstPrimitive), 0x1c);

        assert_eq!(core::mem::size_of::<StageDataHeaderView>(), 0x90);
        assert_eq!(core::mem::size_of::<StageInstanceView>(), 0x10);
        assert_eq!(core::mem::offset_of!(StageInstanceView, position), 4);
        assert_eq!(core::mem::size_of::<StageQuadPrimitiveView>(), 0x1c);
        assert_eq!(core::mem::offset_of!(StageQuadPrimitiveView, position), 8);
        assert_eq!(core::mem::offset_of!(StageQuadPrimitiveView, width), 0x14);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn stage_script_layout_matches_native_32bit() {
        assert_eq!(core::mem::size_of::<StageFogInterpolationView>(), 0x8c);
        assert_eq!(core::mem::offset_of!(StageFogInterpolationView, timer), 0x70);
        assert_eq!(core::mem::offset_of!(StageFogInterpolationView, duration), 0x84);

        assert_eq!(core::mem::offset_of!(StageScriptView, updateChain), 8);
        assert_eq!(core::mem::offset_of!(StageScriptView, earlyDrawChain), 0xc);
        assert_eq!(core::mem::offset_of!(StageScriptView, instruction), 0x4c);
        assert_eq!(
            core::mem::offset_of!(StageScriptView, directionInterpolation),
            0x50
        );
        assert_eq!(
            core::mem::offset_of!(StageScriptView, positionInterpolation),
            0x9c
        );
        assert_eq!(
            core::mem::offset_of!(StageScriptView, fogInterpolation),
            0xe8
        );
        assert_eq!(core::mem::offset_of!(StageScriptView, anm), 0x178);
        assert_eq!(core::mem::offset_of!(StageScriptView, objectVms), 0x17c);
        assert_eq!(core::mem::offset_of!(StageScriptView, scriptVms), 0x180);
        assert_eq!(core::mem::offset_of!(StageScriptView, tint), 0x1ee8);
        assert_eq!(core::mem::offset_of!(StageScriptView, auxiliaryVms), 0x1f08);
        assert_eq!(core::mem::offset_of!(StageScriptView, flags), 0x2a18);
        assert_eq!(core::mem::offset_of!(StageScriptView, transitionTimer), 0x2a1c);
        assert_eq!(core::mem::offset_of!(StageScriptView, frame), 0x2a34);
        assert_eq!(core::mem::offset_of!(StageScriptView, lateDrawChain), 0x2a40);
        assert_eq!(core::mem::offset_of!(StageScriptView, originalData), 0x2a44);
        assert_eq!(
            core::mem::offset_of!(StageScriptView, originalDataSize),
            0x2a48
        );
        assert_eq!(core::mem::offset_of!(StageScriptView, camera), 0x2a4c);
        assert_eq!(core::mem::size_of::<StageScriptView>(), 0x2b64);
    }

    #[test]
    fn fog_set_packs_truncating_bytes() {
        let mut fog = StageFogView::zeroed();
        fog.Set(1.5, 2.5, 10.9, 20.2, 30.7, 255.0);
        assert_eq!(fog.start, 1.5);
        assert_eq!(fog.end, 2.5);
        assert_eq!(fog.blue, 10.9);
        assert_eq!(fog.green, 20.2);
        assert_eq!(fog.red, 30.7);
        assert_eq!(fog.alpha, 255.0);
        assert_eq!(fog.color, 0xff1e_140a);

        let packed = fog.packedColor();
        assert_eq!(packed.blue(), 0x0a);
        assert_eq!(packed.green(), 0x14);
        assert_eq!(packed.red(), 0x1e);
        assert_eq!(packed.alpha(), 0xff);

        // Negative values truncate toward zero then keep the low byte; values
        // above 255 keep the low eight bits too.
        fog.Set(0.0, 0.0, -1.0, 300.0, 0.0, -0.5);
        assert_eq!(fog.color, 0x0000_2cff);

        let constructed = StageFogView::new(3.0, 4.0, 1.0, 2.0, 3.0, 4.0);
        assert_eq!(constructed.color, 0x0403_0201);
    }

    #[test]
    fn fog_arithmetic_repacks_color() {
        let a = StageFogView::new(1.0, 2.0, 10.0, 20.0, 30.0, 40.0);
        let b = StageFogView::new(0.5, 0.25, 1.0, 2.0, 3.0, 4.0);
        let mut out = StageFogView::zeroed();

        a.SubtractTo(&mut out, &b);
        assert_eq!(out.start, 0.5);
        assert_eq!(out.end, 1.75);
        assert_eq!(out.blue, 9.0);
        assert_eq!(out.green, 18.0);
        assert_eq!(out.red, 27.0);
        assert_eq!(out.alpha, 36.0);
        assert_eq!(out.color, 0x241b_1209);

        a.AddTo(&mut out, &b);
        assert_eq!(out.start, 1.5);
        assert_eq!(out.end, 2.25);
        assert_eq!(out.blue, 11.0);
        assert_eq!(out.color, 0x2c21_160b);

        a.ScaleTo(&mut out, 0.5);
        assert_eq!(out.start, 0.5);
        assert_eq!(out.end, 1.0);
        assert_eq!(out.blue, 5.0);
        assert_eq!(out.color, 0x140f_0a05);
    }

    fn fog_interpolation_with_local_clock(
        initial: StageFogView,
        finalFog: StageFogView,
        mode: i32,
        duration: i32,
    ) -> StageFogInterpolationView {
        let mut timer = AnmVmTimerView::new();
        timer.SetCurrent(0);
        // Keep the timer scale off the shared g_AnmGameSpeed global so these
        // tests stay independent of other modules. Test-only tiny leak.
        let scale = Box::leak(Box::new(1.0f32));
        timer.scale = scale as *mut f32;
        StageFogInterpolationView {
            initial,
            r#final: finalFog,
            initialTangent: StageFogView::zeroed(),
            finalTangent: StageFogView::zeroed(),
            timer,
            duration,
            mode,
        }
    }

    #[test]
    fn fog_interpolation_linear_and_completion() {
        let initial = StageFogView::new(0.0, 10.0, 0.0, 0.0, 0.0, 0.0);
        let finalFog = StageFogView::new(0.0, 30.0, 100.0, 0.0, 0.0, 255.0);
        let mut interp = fog_interpolation_with_local_clock(
            initial,
            finalFog,
            ANM_INTERPOLATION_LINEAR,
            4,
        );
        let mut output = StageFogView::zeroed();
        let result = interp.Evaluate(&mut output as *mut StageFogView);
        assert_eq!(result, &mut output as *mut StageFogView);
        assert_eq!(interp.timer.current, 1);
        assert_eq!(interp.duration, 4);
        assert_eq!(output.end, 15.0);
        assert_eq!(output.blue, 25.0);
        assert_eq!(output.alpha, 63.75);
        assert_eq!(output.color, 0x3f00_0019);

        // Non-additive completion returns final and clears duration.
        interp.duration = 1;
        interp.timer.SetCurrent(0);
        let mut completed = StageFogView::zeroed();
        interp.Evaluate(&mut completed as *mut StageFogView);
        assert_eq!(interp.duration, 0);
        assert_eq!(interp.timer.current, 1);
        assert_eq!(completed.blue, 100.0);
        assert_eq!(completed.alpha, 255.0);
        assert_eq!(completed.color, 0xff00_0064);
    }

    #[test]
    fn fog_interpolation_add_accumulates_and_returns_initial() {
        let initial = StageFogView::new(0.0, 0.0, 10.0, 0.0, 0.0, 50.0);
        let finalFog = StageFogView::new(0.0, 0.0, 2.0, 0.0, 0.0, 100.0);
        let mut interp = fog_interpolation_with_local_clock(
            initial,
            finalFog,
            ANM_INTERPOLATION_ADD,
            5,
        );
        let mut output = StageFogView::zeroed();
        interp.Evaluate(&mut output as *mut StageFogView);
        assert_eq!(output.blue, 12.0);
        assert_eq!(output.alpha, 150.0);
        assert_eq!(output.color, 0x9600_000c);

        // Second active frame adds final again (initial now holds the sum).
        interp.Evaluate(&mut output as *mut StageFogView);
        assert_eq!(output.blue, 14.0);
        assert_eq!(output.alpha, 250.0);
        assert_eq!(interp.timer.current, 2);

        // Completion for additive mode 7 returns the accumulated initial.
        interp.duration = 1;
        interp.timer.SetCurrent(0);
        let mut completed = StageFogView::zeroed();
        interp.Evaluate(&mut completed as *mut StageFogView);
        assert_eq!(interp.duration, 0);
        assert_eq!(completed.blue, 14.0);
        assert_eq!(completed.alpha, 250.0);
        assert_eq!(completed.color, 0xfa00_000e);
    }

    #[test]
    fn fog_interpolation_accelerate_advances_tangents() {
        let initial = StageFogView::new(0.0, 0.0, 10.0, 0.0, 0.0, 0.0);
        let finalFog = StageFogView::new(0.0, 0.0, 4.0, 0.0, 0.0, 0.0);
        let mut initialTangent = StageFogView::zeroed();
        initialTangent.Set(0.0, 0.0, 1.0, 0.0, 0.0, 0.0);
        let mut finalTangent = StageFogView::zeroed();
        // ACCELERATE integrates finalTangent into initial and final into the
        // tangent; initialTangent is not used by this mode.
        finalTangent.Set(0.0, 0.0, 1.0, 0.0, 0.0, 0.0);
        let mut view = StageFogInterpolationView {
            initial,
            r#final: finalFog,
            initialTangent,
            finalTangent,
            timer: AnmVmTimerView::new(),
            duration: 3,
            mode: ANM_INTERPOLATION_ACCELERATE,
        };
        view.timer.SetCurrent(0);
        let leaked = Box::leak(Box::new(1.0f32));
        view.timer.scale = leaked as *mut f32;
        let mut output = StageFogView::zeroed();
        view.Evaluate(&mut output as *mut StageFogView);
        assert_eq!(view.initial.blue, 11.0);
        assert_eq!(view.finalTangent.blue, 4.0);
        assert_eq!(output.blue, 11.0);
    }
}
