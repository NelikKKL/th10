// Port of EclVm.hpp (types, wire-layout views, inline methods and forward
// declarations).
//
// Methods declared in EclVm.hpp but implemented in EclVm.cpp are intentionally
// not declared here in this batch (no inline body depends on them):
//   - EclVmStackView::Push/Pop/PopWord/PopInt/PopFloat/EnterFrame/LeaveFrame
//   - EclVmContext::ReadInt/ReadFloat/ReadIntValue/ReadFloatValue/ResolveInt/
//     ResolveFloat/Run/StartSubroutine
//   - EclVmScriptDatabase::AddScriptData/LoadPackage/FindSubroutine/CreateHost
//   - EclVmHost::DispatchEclInstruction/ReadEclInt/ResolveEclInt/ReadEclFloat/
//     ResolveEclFloat/Run/SpawnThread/FindThread/StopAllThreads
//
// struct EnemyEclHostBaseView is only forward-declared in EclVm.hpp and is
// defined in Enemy.hpp (not ported in this batch); it is only referenced by
// the omitted EclVmScriptDatabase::CreateHost declaration.

use core::ffi::c_void;
use core::ptr::null_mut;

// ---------------------------------------------------------------------------
// Scalar and wire-layout views
// ---------------------------------------------------------------------------

// C++ union EclVmScalar. Each typed ECL VM stack value occupies exactly one
// four-byte word on i386/wasm32. On 64-bit native hosts the instruction
// pointer widens the union to 8 bytes (matching what the C++ struct would be
// on x64); 4-byte layout checks live under cfg(target_pointer_width = "32").
#[repr(C)]
pub union EclVmScalar {
    pub integer: i32,
    pub bits: u32,
    pub real: f32,
    pub instruction: *mut EclVmInstruction,
}

impl Copy for EclVmScalar {}
impl Clone for EclVmScalar {
    fn clone(&self) -> Self {
        *self
    }
}

impl EclVmScalar {
    pub const ZERO: Self = Self { bits: 0 };
}

// The VM value stack prefixes each typed scalar with a four-byte tag slot.
// Push writes only the first byte and skips the other three untouched;
// Pop reads that first byte. This is an observed stack wire layout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EclVmStackTypeSlotView {
    pub r#type: u8,
    pub unknown001: [u8; 3],
}

// A saved stack dword is used for the caller's frame base (ENTER/LEAVE)
// and for StartSubroutine's separately preserved word. Unlike a typed
// scalar it has no four-byte type prefix; its full value is overwritten.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EclVmStackSavedWordView {
    pub value: i32,
}

// FORMAT's counted arguments are eight-byte records: a tag followed by
// an opaque three-byte gap and the original 32-bit scalar bit representation.
#[repr(C)]
pub struct EclVmFormatArgumentView {
    pub r#type: i8,
    pub unknown001: [u8; 3],
    // C++ anonymous union { int integer; float real; EclVmScalar scalar; }.
    // Kept as `scalar` (same storage; integer/real are exposed as methods).
    pub scalar: EclVmScalar,
}

impl EclVmFormatArgumentView {
    pub fn integer(&self) -> i32 {
        unsafe { self.scalar.integer }
    }

    pub fn set_integer(&mut self, value: i32) {
        self.scalar.integer = value;
    }

    pub fn real(&self) -> f32 {
        unsafe { self.scalar.real }
    }

    pub fn set_real(&mut self, value: f32) {
        self.scalar.real = value;
    }
}

// The FORMAT opcode begins with a byte count followed by its inline text;
// the remaining packed arguments start after the counted string. This is a
// flexible on-disk prefix, NOT a fixed-size owned C++ allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EclVmFormatInlinePrefixView {
    pub inlineBytes: i32,
    // C++ `char text[1]`; text is treated as raw bytes (Shift-JIS/ASCII).
    pub text: [u8; 1],
}

// CALL operand descriptors use a source type, a requested destination
// type, two unknown bytes, then a 32-bit scalar. Unlike FORMAT arguments,
// both tag bytes are independently read by StartSubroutine.
#[repr(C)]
pub struct EclVmCallArgumentView {
    pub sourceType: u8,
    pub destinationType: u8,
    pub unknown002: [u8; 2],
    // C++ anonymous union { int integer; float real; EclVmScalar scalar; }.
    // Kept as `scalar` (same storage; integer/real are exposed as methods).
    pub scalar: EclVmScalar,
}

impl EclVmCallArgumentView {
    pub fn integer(&self) -> i32 {
        unsafe { self.scalar.integer }
    }

    pub fn set_integer(&mut self, value: i32) {
        self.scalar.integer = value;
    }

    pub fn real(&self) -> f32 {
        unsafe { self.scalar.real }
    }

    pub fn set_real(&mut self, value: f32) {
        self.scalar.real = value;
    }
}

// The instruction header stores the operand-indirection selector as one
// unsigned 16-bit word. Bit n describes the nth encoded operand; unused
// bits are preserved by readers rather than promoted to wider flags.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EclVmOperandIndirectMaskView {
    pub bits: u16,
}

// The shared normal/conditional JUMP opcodes use two 32-bit words:
// a signed byte displacement in the script and the target time.
// SpawnThreadWithId begins with a count of inline bytes; subsequent
// operands follow at the byte count plus the first dword, rounded by
// the target's explicit shift/division. Both views are variable-length
// stream prefixes, not independent fixed-size allocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EclVmJumpOperandsView {
    pub instructionByteOffset: i32,
    pub targetTime: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EclVmSpawnThreadInlinePrefixView {
    pub inlineBytes: i32,
    pub inlineData: [u8; 1],
}

// CALL uses a counted inline subroutine name before its tagged 8-byte
// argument descriptors. Both are serialized byte-stream fragments; the
// encoded byte count, not sizeof this view, finds the argument tail.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EclVmCallInlinePrefixView {
    pub inlineNameBytes: i32,
    // C++ `char subroutineName[1]`; ASCII name bytes.
    pub subroutineName: [u8; 1],
}

// C++ anonymous union at EclVmInstruction+0x10. Member names match the
// original union members. Arrays are sized to the union's on-target 8-byte
// payload (the original declares flexible [1] arrays followed by stream data).
#[repr(C)]
pub union EclVmInstructionOperandsView {
    pub operands: [u8; 8],
    pub integerOperands: [i32; 2],
    pub floatOperands: [f32; 2],
    pub scalarOperands: [EclVmScalar; 1],
    pub jumpOperands: EclVmJumpOperandsView,
    pub spawnThreadOperands: EclVmSpawnThreadInlinePrefixView,
    pub callOperands: EclVmCallInlinePrefixView,
}

impl Copy for EclVmInstructionOperandsView {}
impl Clone for EclVmInstructionOperandsView {
    fn clone(&self) -> Self {
        *self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EclVmInstruction {
    pub time: i32,
    pub opcode: i16,
    pub size: u16,
    // C++ anonymous union { unsigned short operandFlags;
    // EclVmOperandIndirectMaskView operandMask; }. Kept as the raw word plus
    // operandMask()/set_operandMask() aliases.
    pub operandFlags: u16,
    pub difficultyMask: u8,
    pub operandCount: u8,
    pub unknown0C: [u8; 4],
    // C++ anonymous union: operands/integerOperands/floatOperands/
    // scalarOperands/jumpOperands/spawnThreadOperands/callOperands.
    pub operands: EclVmInstructionOperandsView,
}

impl EclVmInstruction {
    pub fn operandMask(&self) -> EclVmOperandIndirectMaskView {
        EclVmOperandIndirectMaskView {
            bits: self.operandFlags,
        }
    }

    pub fn set_operandMask(&mut self, value: EclVmOperandIndirectMaskView) {
        self.operandFlags = value.bits;
    }

    // Direct aliases for the typed views of the anonymous operands union.
    pub fn jumpOperands(&self) -> EclVmJumpOperandsView {
        unsafe { self.operands.jumpOperands }
    }

    pub fn spawnThreadOperands(&self) -> EclVmSpawnThreadInlinePrefixView {
        unsafe { self.operands.spawnThreadOperands }
    }

    pub fn callOperands(&self) -> EclVmCallInlinePrefixView {
        unsafe { self.operands.callOperands }
    }

    // The encoded size and branch operands are measured in bytes, not
    // EclVmInstruction objects. Keep signed offsets for backward jumps.
    // Original i386 address arithmetic adds their low 32-bit words even
    // when jumping behind the current variable-length instruction object.
    // On wasm32 usize is 32-bit, so wrapping_add reproduces that arithmetic;
    // on 64-bit hosts it keeps the byte displacement without truncation.
    pub fn AtByteOffset(&mut self, distance: i32) -> *mut EclVmInstruction {
        let base = self as *mut EclVmInstruction as usize;
        base.wrapping_add(distance as isize as usize) as *mut EclVmInstruction
    }
}

// ---------------------------------------------------------------------------
// VM stack, context, threads
// ---------------------------------------------------------------------------

#[repr(C)]
pub struct EclVmStackView {
    pub data: [u8; 0x1000],
    pub stackTop: i32,
    pub frameBase: i32,
    // !Unpin: the VM aliases this memory, so `&mut` must not imply noalias.
    aliasMarker: core::marker::PhantomPinned,
}

impl EclVmStackView {
    // EclVmStackView() : stackTop(0), frameBase(0) {}
    // C++ leaves `data` uninitialized in the constructor; zeroed here.
    pub const fn new() -> Self {
        Self {
            data: [0u8; 0x1000],
            stackTop: 0,
            frameBase: 0,
            aliasMarker: core::marker::PhantomPinned,
        }
    }
}

pub static mut g_EclVmBudgetHit: i32 = 0;
pub static mut g_EclVmBudgetPc: usize = 0;
pub static mut g_EclVmBudgetOpcode: i16 = 0;
pub static mut g_EclVmBudgetTime: f32 = 0.0;
pub static mut g_EclVmBudgetContext: *mut EclVmContext = core::ptr::null_mut();
pub static mut g_EclVmBudgetHost: *mut EclVmHost = core::ptr::null_mut();
pub static mut g_EclVmBudgetCurTime: f32 = 0.0;
pub static mut g_EclVmBudgetInstrTime: i32 = 0;
pub static mut g_EclVmBudgetDiff: u8 = 0;
pub static mut g_EclVmBudgetLocal: [i32; 8] = [0; 8];

#[repr(C)]
pub struct EclVmContext {
    pub currentTime: f32,
    pub instruction: *mut EclVmInstruction,
    pub stack: EclVmStackView,
    pub threadId: i32,
    pub host: *mut EclVmHost,
    pub threadControl: i32,
    pub difficultyMask: u8,
    pub unknown101D: [u8; 3],
    // C++ anonymous union of `unsigned int flags` with bitfields
    // { threadFlag0 : 1; unknownFlags1To31 : 31; }. Kept as the raw word plus
    // bitfield accessors.
    pub flags: u32,
    // !Unpin: the VM aliases this memory, so `&mut` must not imply noalias.
    aliasMarker: core::marker::PhantomPinned,
}

impl EclVmContext {
    pub fn threadFlag0(&self) -> u32 {
        self.flags & 1
    }

    pub fn set_threadFlag0(&mut self, value: u32) {
        self.flags = (self.flags & !1u32) | (value & 1);
    }

    pub fn unknownFlags1To31(&self) -> u32 {
        self.flags >> 1
    }

    pub fn set_unknownFlags1To31(&mut self, value: u32) {
        self.flags = (self.flags & 1u32) | ((value & 0x7fff_ffff) << 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EclVmThreadNode {
    pub context: *mut EclVmContext,
    pub next: *mut EclVmThreadNode,
    pub previous: *mut EclVmThreadNode,
}

impl EclVmThreadNode {
    pub const fn new() -> Self {
        Self {
            context: null_mut(),
            next: null_mut(),
            previous: null_mut(),
        }
    }
}

// ---------------------------------------------------------------------------
// Serialized script database views
// ---------------------------------------------------------------------------

// A serialized subroutine has sixteen bytes of native header before its
// first variable-length instruction. The prefix contents are still opaque;
// the 0x10 instruction origin is established by the exact search leaf.
#[repr(C)]
pub struct EclVmSubroutineStreamView {
    pub unknown000: [u8; 0x10],
    pub firstInstruction: [EclVmInstruction; 1],
}

#[repr(C)]
pub struct EclVmSubroutineEntry {
    // C++ `const char *name`; ASCII name bytes.
    pub name: *const u8,
    pub header: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EclVmScriptFileHeader {
    pub magic: u32,
    pub version: u16,
    pub includeLength: u16,
    pub includeOffset: u32,
    pub zero0C: u32,
    pub subroutineCount: u16,
    pub unknown12: u16,
    pub zero14: [u32; 4],
}

// An SCPT file holds one 32-bit instruction offset per subroutine after
// its 0x24-byte header and counted include payload. The counted name stream
// immediately follows the offsets; it is not a C++ pointer array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EclVmSerializedSubroutineOffsetView {
    pub instructionOffset: u32,
}

#[repr(C)]
pub struct EclVmScriptDatabase {
    // Implicit C++ vptr from virtual AddScriptData/LoadPackage (pure virtual),
    // unnamed in the header. Kept explicitly so 32-bit field offsets match the
    // original layout.
    pub __vtable: *const c_void,
    pub fileCount: i32,
    pub subroutineCount: i32,
    pub files: [*mut EclVmScriptFileHeader; 32],
    pub subroutines: *mut EclVmSubroutineEntry,
    pub unknown090: [u8; 0x1008],
}

#[repr(C)]
pub struct EclVmHost {
    // Implicit C++ vptr from virtual DispatchEclInstruction/ReadEclInt/
    // ResolveEclInt/ReadEclFloat/ResolveEclFloat, unnamed in the header.
    pub __vtable: *const c_void,
    pub activeContext: *mut EclVmContext,
    pub embeddedContext: EclVmContext,
    pub scriptDatabase: *mut EclVmScriptDatabase,
    pub threadList: EclVmThreadNode,
    // !Unpin: the VM aliases this memory, so `&mut` must not imply noalias.
    aliasMarker: core::marker::PhantomPinned,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_call_argument_aliases() {
        let mut arg = EclVmFormatArgumentView {
            r#type: b'f' as i8,
            unknown001: [0; 3],
            scalar: EclVmScalar::ZERO,
        };
        arg.set_real(2.5);
        assert_eq!(arg.real(), 2.5);
        assert_eq!(unsafe { arg.scalar.real }, 2.5);
        arg.set_integer(-7);
        assert_eq!(arg.integer(), -7);
        assert_eq!(unsafe { arg.scalar.integer }, -7);

        let mut callArg = EclVmCallArgumentView {
            sourceType: b'f',
            destinationType: b'i',
            unknown002: [0; 2],
            scalar: EclVmScalar::ZERO,
        };
        callArg.set_real(1.0);
        assert_eq!(callArg.real(), 1.0);
        callArg.set_integer(0x1234_5678);
        assert_eq!(callArg.integer(), 0x1234_5678);
        assert_eq!(callArg.sourceType, b'f');
        assert_eq!(callArg.destinationType, b'i');
    }

    #[test]
    fn wire_layout_offsets() {
        assert_eq!(core::mem::size_of::<EclVmStackTypeSlotView>(), 4);
        assert_eq!(core::mem::offset_of!(EclVmStackTypeSlotView, r#type), 0);
        assert_eq!(core::mem::size_of::<EclVmStackSavedWordView>(), 4);
        assert_eq!(core::mem::offset_of!(EclVmStackSavedWordView, value), 0);
        assert_eq!(core::mem::size_of::<EclVmOperandIndirectMaskView>(), 2);

        assert_eq!(core::mem::size_of::<EclVmJumpOperandsView>(), 8);
        assert_eq!(
            core::mem::offset_of!(EclVmJumpOperandsView, targetTime),
            4
        );
        assert_eq!(
            core::mem::offset_of!(EclVmSpawnThreadInlinePrefixView, inlineData),
            4
        );
        assert_eq!(
            core::mem::offset_of!(EclVmCallInlinePrefixView, subroutineName),
            4
        );
        assert_eq!(core::mem::offset_of!(EclVmFormatInlinePrefixView, text), 4);

        assert_eq!(core::mem::offset_of!(EclVmInstruction, opcode), 0x04);
        assert_eq!(core::mem::offset_of!(EclVmInstruction, size), 0x06);
        assert_eq!(
            core::mem::offset_of!(EclVmInstruction, operandFlags),
            0x08
        );
        assert_eq!(
            core::mem::offset_of!(EclVmInstruction, difficultyMask),
            0x0A
        );
        assert_eq!(core::mem::offset_of!(EclVmInstruction, operandCount), 0x0B);
        assert_eq!(core::mem::offset_of!(EclVmInstruction, operands), 0x10);
        // All EclVmInstructionOperandsView union members share offset 0 by
        // definition; the absolute offsets are 0x10 + their own field offsets.
        assert_eq!(
            core::mem::offset_of!(EclVmInstruction, operands)
                + core::mem::offset_of!(EclVmJumpOperandsView, targetTime),
            0x14
        );
        assert_eq!(
            core::mem::offset_of!(EclVmInstruction, operands)
                + core::mem::offset_of!(EclVmSpawnThreadInlinePrefixView, inlineData),
            0x14
        );
        assert_eq!(
            core::mem::offset_of!(EclVmInstruction, operands)
                + core::mem::offset_of!(EclVmCallInlinePrefixView, subroutineName),
            0x14
        );

        assert_eq!(core::mem::offset_of!(EclVmSubroutineStreamView, firstInstruction), 0x10);
        assert_eq!(core::mem::size_of::<EclVmScriptFileHeader>(), 0x24);
        assert_eq!(
            core::mem::offset_of!(EclVmScriptFileHeader, includeLength),
            0x06
        );
        assert_eq!(
            core::mem::offset_of!(EclVmScriptFileHeader, subroutineCount),
            0x10
        );
        assert_eq!(
            core::mem::size_of::<EclVmSerializedSubroutineOffsetView>(),
            4
        );
        assert_eq!(
            core::mem::offset_of!(EclVmSerializedSubroutineOffsetView, instructionOffset),
            0
        );
    }

    #[test]
    fn instruction_at_byte_offset_and_operands() {
        let mut storage = [0u64; 8];
        let base = storage.as_mut_ptr() as *mut EclVmInstruction;
        unsafe {
            (*base).opcode = 0x0042;
            (*base).operands = EclVmInstructionOperandsView {
                jumpOperands: EclVmJumpOperandsView {
                    instructionByteOffset: 16,
                    targetTime: 90,
                },
            };
            assert_eq!((*base).opcode, 0x0042);
            assert_eq!((*base).operands.jumpOperands.targetTime, 90);
            assert_eq!((*base).operands.jumpOperands.instructionByteOffset, 16);
            assert_eq!((*base).jumpOperands().targetTime, 90);

            assert_eq!((*base).operandMask().bits, 0);
            (*base).set_operandMask(EclVmOperandIndirectMaskView { bits: 0x1234 });
            assert_eq!((*base).operandFlags, 0x1234);
            assert_eq!((*base).operandMask().bits, 0x1234);

            let next = (*base).AtByteOffset(8);
            assert_eq!(next as usize, base as usize + 8);
            let back = (*base).AtByteOffset(-8);
            assert_eq!(back as usize, base as usize - 8);
        }
    }

    #[test]
    fn stack_view_constructor_and_context_flags() {
        let stack = EclVmStackView::new();
        assert_eq!(stack.stackTop, 0);
        assert_eq!(stack.frameBase, 0);
        assert_eq!(stack.data.len(), 0x1000);

        // EclVmContext is all integer/float/raw-pointer fields, so an all-zero
        // byte pattern is a valid value for exercising the bitfield helpers.
        let mut context: EclVmContext =
            unsafe { core::mem::MaybeUninit::<EclVmContext>::zeroed().assume_init() };
        assert_eq!(context.threadFlag0(), 0);
        context.set_threadFlag0(1);
        assert_eq!(context.threadFlag0(), 1);
        context.set_unknownFlags1To31(0x7fff_ffff);
        assert_eq!(context.unknownFlags1To31(), 0x7fff_ffff);
        assert_eq!(context.flags, 0xffff_ffff);
        context.set_unknownFlags1To31(0);
        assert_eq!(context.flags, 1);
        context.set_threadFlag0(0);
        assert_eq!(context.flags, 0);
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn native_32bit_layout() {
        assert_eq!(core::mem::size_of::<EclVmScalar>(), 4);
        assert_eq!(core::mem::size_of::<EclVmFormatArgumentView>(), 0x08);
        assert_eq!(core::mem::offset_of!(EclVmFormatArgumentView, scalar), 0x04);
        assert_eq!(core::mem::size_of::<EclVmCallArgumentView>(), 0x08);
        assert_eq!(core::mem::offset_of!(EclVmCallArgumentView, sourceType), 0x00);
        assert_eq!(
            core::mem::offset_of!(EclVmCallArgumentView, destinationType),
            0x01
        );
        assert_eq!(core::mem::offset_of!(EclVmCallArgumentView, scalar), 0x04);
        assert_eq!(core::mem::size_of::<EclVmInstruction>(), 0x18);

        assert_eq!(core::mem::size_of::<EclVmStackView>(), 0x1008);
        assert_eq!(core::mem::size_of::<EclVmContext>(), 0x1024);
        assert_eq!(core::mem::offset_of!(EclVmContext, instruction), 0x04);
        assert_eq!(core::mem::offset_of!(EclVmContext, stack), 0x08);
        assert_eq!(
            core::mem::offset_of!(EclVmContext, stack)
                + core::mem::offset_of!(EclVmStackView, stackTop),
            0x1008
        );
        assert_eq!(
            core::mem::offset_of!(EclVmContext, stack)
                + core::mem::offset_of!(EclVmStackView, frameBase),
            0x100C
        );
        assert_eq!(core::mem::offset_of!(EclVmContext, threadId), 0x1010);
        assert_eq!(core::mem::offset_of!(EclVmContext, host), 0x1014);
        assert_eq!(core::mem::offset_of!(EclVmContext, threadControl), 0x1018);
        assert_eq!(
            core::mem::offset_of!(EclVmContext, difficultyMask),
            0x101C
        );
        assert_eq!(core::mem::offset_of!(EclVmContext, flags), 0x1020);

        assert_eq!(core::mem::size_of::<EclVmThreadNode>(), 0x0C);
        assert_eq!(core::mem::size_of::<EclVmSubroutineEntry>(), 0x08);

        assert_eq!(
            core::mem::offset_of!(EclVmScriptDatabase, fileCount),
            0x04
        );
        assert_eq!(
            core::mem::offset_of!(EclVmScriptDatabase, subroutineCount),
            0x08
        );
        assert_eq!(core::mem::offset_of!(EclVmScriptDatabase, files), 0x0C);
        assert_eq!(
            core::mem::offset_of!(EclVmScriptDatabase, subroutines),
            0x8C
        );
        assert_eq!(core::mem::size_of::<EclVmScriptDatabase>(), 0x1098);

        assert_eq!(core::mem::offset_of!(EclVmHost, activeContext), 0x04);
        assert_eq!(core::mem::offset_of!(EclVmHost, embeddedContext), 0x08);
        assert_eq!(core::mem::offset_of!(EclVmHost, scriptDatabase), 0x102C);
        assert_eq!(core::mem::offset_of!(EclVmHost, threadList), 0x1030);
        assert_eq!(core::mem::size_of::<EclVmHost>(), 0x103C);
    }
}


// ===========================================================================
// EclVm.cpp port: stack, operand access, script database, host and Run
// ===========================================================================

// EclVmOpcode (selector table covers 0x00..0x57; omitted values go to the
// host's extended dispatcher).
pub const ECL_VM_NOP: i16 = 0x00;
pub const ECL_VM_TERMINATE: i16 = 0x01;
pub const ECL_VM_RETURN: i16 = 0x0A;
pub const ECL_VM_CALL: i16 = 0x0B;
pub const ECL_VM_JUMP: i16 = 0x0C;
pub const ECL_VM_JUMP_IF_FALSE: i16 = 0x0D;
pub const ECL_VM_JUMP_IF_TRUE: i16 = 0x0E;
pub const ECL_VM_SPAWN_THREAD: i16 = 0x0F;
pub const ECL_VM_SPAWN_THREAD_WITH_ID: i16 = 0x10;
pub const ECL_VM_STOP_THREAD: i16 = 0x11;
pub const ECL_VM_SET_THREAD_FLAG: i16 = 0x12;
pub const ECL_VM_CLEAR_THREAD_FLAG: i16 = 0x13;
pub const ECL_VM_SET_THREAD_CONTROL: i16 = 0x14;
pub const ECL_VM_STOP_ALL_THREADS: i16 = 0x15;
pub const ECL_VM_EVALUATE_FORMAT_OPERANDS: i16 = 0x1E;
pub const ECL_VM_ENTER_FRAME: i16 = 0x28;
pub const ECL_VM_LEAVE_FRAME: i16 = 0x29;
pub const ECL_VM_PUSH_INT: i16 = 0x2A;
pub const ECL_VM_STORE_INT: i16 = 0x2B;
pub const ECL_VM_PUSH_FLOAT: i16 = 0x2C;
pub const ECL_VM_STORE_FLOAT: i16 = 0x2D;
pub const ECL_VM_ADD_INT: i16 = 0x32;
pub const ECL_VM_ADD_FLOAT: i16 = 0x33;
pub const ECL_VM_SUBTRACT_INT: i16 = 0x34;
pub const ECL_VM_SUBTRACT_FLOAT: i16 = 0x35;
pub const ECL_VM_MULTIPLY_INT: i16 = 0x36;
pub const ECL_VM_MULTIPLY_FLOAT: i16 = 0x37;
pub const ECL_VM_DIVIDE_INT: i16 = 0x38;
pub const ECL_VM_DIVIDE_FLOAT: i16 = 0x39;
pub const ECL_VM_MODULO_INT: i16 = 0x3A;
pub const ECL_VM_EQUAL_INT: i16 = 0x3B;
pub const ECL_VM_EQUAL_FLOAT: i16 = 0x3C;
pub const ECL_VM_NOT_EQUAL_INT: i16 = 0x3D;
pub const ECL_VM_NOT_EQUAL_FLOAT: i16 = 0x3E;
pub const ECL_VM_LESS_INT: i16 = 0x3F;
pub const ECL_VM_LESS_FLOAT: i16 = 0x40;
pub const ECL_VM_LESS_EQUAL_INT: i16 = 0x41;
pub const ECL_VM_LESS_EQUAL_FLOAT: i16 = 0x42;
pub const ECL_VM_GREATER_INT: i16 = 0x43;
pub const ECL_VM_GREATER_FLOAT: i16 = 0x44;
pub const ECL_VM_GREATER_EQUAL_INT: i16 = 0x45;
pub const ECL_VM_GREATER_EQUAL_FLOAT: i16 = 0x46;
pub const ECL_VM_NOT_INT: i16 = 0x47;
pub const ECL_VM_NOT_FLOAT: i16 = 0x48;
pub const ECL_VM_LOGICAL_OR: i16 = 0x49;
pub const ECL_VM_LOGICAL_AND: i16 = 0x4A;
pub const ECL_VM_BITWISE_XOR: i16 = 0x4B;
pub const ECL_VM_BITWISE_OR: i16 = 0x4C;
pub const ECL_VM_BITWISE_AND: i16 = 0x4D;
pub const ECL_VM_POST_DECREMENT_INT: i16 = 0x4E;
pub const ECL_VM_SINE: i16 = 0x4F;
pub const ECL_VM_COSINE: i16 = 0x50;
pub const ECL_VM_POLAR_TO_CARTESIAN: i16 = 0x51;
pub const ECL_VM_NORMALIZE_ANGLE: i16 = 0x52;
pub const ECL_VM_SUBTRACT_TIME: i16 = 0x53;
pub const ECL_VM_NEGATE_INT: i16 = 0x54;
pub const ECL_VM_NEGATE_FLOAT_STORAGE: i16 = 0x55;
pub const ECL_VM_LENGTH_SQUARED: i16 = 0x56;
pub const ECL_VM_POINT_ANGLE: i16 = 0x57;

// Virtual host hooks. The original EclVmScriptDatabase/EclVmHost are abstract
// C++ classes; the EnemyEclHost/EnemyFullObject overrides live in Enemy.cpp
// and EnemyEclDispatcher.cpp. The EclVmHost prefix shares the target-proven
// layout with EnemyEclHostBaseView / EnemyFullObjectView, so the hooks cast
// the host pointer back to the concrete Enemy views.
pub unsafe fn ecl_load_package(database: *mut EclVmScriptDatabase, data: *mut u8) {
    if database.is_null() {
        return;
    }
    // EnemyEclResourceView derives from EnemyEclResourceBaseView (database is
    // its leading field); the virtual override is EnemyEclResourceView::LoadPackage.
    let resource = database as *mut crate::Enemy::EnemyEclResourceView;
    let _ = (*resource).LoadPackage(data as *const u8);
}

pub unsafe fn ecl_host_read_int(host: *mut EclVmHost, value: i32) -> i32 {
    if host.is_null() {
        return 0;
    }
    let enemy = host as *mut crate::Enemy::EnemyFullObjectView;
    (*enemy).ReadIntOperand(value)
}

pub unsafe fn ecl_host_resolve_int(host: *mut EclVmHost, value: i32) -> *mut i32 {
    if host.is_null() {
        return null_mut();
    }
    let enemy = host as *mut crate::Enemy::EnemyFullObjectView;
    (*enemy).ResolveIntOperand(value)
}

pub unsafe fn ecl_host_read_float(host: *mut EclVmHost, value: i32) -> f32 {
    if host.is_null() {
        return 0.0f32;
    }
    let enemy = host as *mut crate::Enemy::EnemyFullObjectView;
    (*enemy).ReadFloatOperand(value)
}

pub unsafe fn ecl_host_resolve_float(host: *mut EclVmHost, value: i32) -> *mut f32 {
    if host.is_null() {
        return null_mut();
    }
    let enemy = host as *mut crate::Enemy::EnemyFullObjectView;
    (*enemy).ResolveFloatOperand(value)
}

pub unsafe fn ecl_host_dispatch_instruction(host: *mut EclVmHost) -> i32 {
    if host.is_null() {
        return 0;
    }
    let enemy = host as *mut crate::Enemy::EnemyFullObjectView;
    (*enemy).DispatchEclInstruction()
}

// ---------------------------------------------------------------------------
// Instruction operand access (flat 32-bit word arithmetic, stride 4)
// ---------------------------------------------------------------------------

#[inline]
fn ecl_operand_base(instruction: *const EclVmInstruction) -> *mut u8 {
    // offsetof(EclVmInstruction, scalarOperands) == 0x10 on both 32/64-bit.
    (instruction as *mut u8).wrapping_add(0x10)
}

#[inline]
unsafe fn ecl_operand_int(instruction: *const EclVmInstruction, index: u32) -> i32 {
    let p = ecl_operand_base(instruction)
        .wrapping_add((index as usize).wrapping_mul(4)) as *const i32;
    *p
}

#[inline]
unsafe fn ecl_operand_float(instruction: *const EclVmInstruction, index: u32) -> f32 {
    let p = ecl_operand_base(instruction)
        .wrapping_add((index as usize).wrapping_mul(4)) as *const f32;
    *p
}

#[inline]
unsafe fn ecl_is_operand_indirect(instruction: *const EclVmInstruction, index: u32) -> bool {
    (((*instruction).operandFlags as u32) & (1u32.wrapping_shl(index))) != 0
}

unsafe fn ecl_cstr_len(s: *const u8) -> usize {
    let mut n = 0usize;
    while *s.add(n) != 0 {
        n += 1;
    }
    n
}

unsafe fn ecl_cstr_cmp(a: *const u8, b: *const u8) -> i32 {
    let mut i = 0usize;
    loop {
        let ca = *a.add(i) as i32;
        let cb = *b.add(i) as i32;
        if ca != cb {
            return ca - cb;
        }
        if ca == 0 {
            return 0;
        }
        i += 1;
    }
}

#[inline]
unsafe fn ecl_pop_int(context: *mut EclVmContext, destination: *mut i32) {
    (*context).stack.PopInt(destination);
}

#[inline]
unsafe fn ecl_pop_float(context: *mut EclVmContext, destination: *mut f32) {
    (*context).stack.PopFloat(destination);
}

#[inline]
unsafe fn ecl_push_int(context: *mut EclVmContext, value: i32) {
    (*context)
        .stack
        .Push(b'i', 4, &value as *const i32 as *const c_void);
}

// ---------------------------------------------------------------------------
// EclVmStackView
// ---------------------------------------------------------------------------

impl EclVmStackView {
    pub unsafe fn Push(&mut self, r#type: u8, size: i32, value: *const c_void) -> i32 {
        let nextStackTopBits = (self.stackTop as u32).wrapping_add(size as u32);
        let nextStackTop = nextStackTopBits as i32;
        if nextStackTop >= 0x1000 || nextStackTop < 0 {
            return -1;
        }
        let data = self.data.as_mut_ptr();

        if r#type != 0 {
            let top = self.stackTop as u32 as usize;
            if top + 4 > self.data.len() {
                return -1;
            }
            // Push writes only the first byte of the 4-byte type slot.
            *data.add(top) = r#type;
            self.stackTop = (self.stackTop as u32).wrapping_add(4) as i32;
        }

        let top = self.stackTop as u32 as usize;
        let n = size as u32 as usize;
        if top + n > self.data.len() {
            return -1;
        }
        if n != 0 {
            core::ptr::copy_nonoverlapping(value as *const u8, data.add(top), n);
        }
        self.stackTop = (self.stackTop as u32).wrapping_add(size as u32) as i32;
        0
    }

    pub unsafe fn Pop(&mut self, r#type: u8, size: i32, value: *mut c_void) -> i32 {
        if self.stackTop - size < 0 {
            return -1;
        }
        let data = self.data.as_mut_ptr();
        self.stackTop -= size;
        let top = self.stackTop as u32 as usize;
        let n = size as u32 as usize;
        if top + n > self.data.len() {
            return -1;
        }
        if n != 0 {
            core::ptr::copy_nonoverlapping(data.add(top), value as *mut u8, n);
        }

        if r#type != 0 {
            if self.stackTop < 4 {
                return -1;
            }
            self.stackTop -= 4;
            let storedType = *data.add(self.stackTop as usize);
            if storedType != b'f' {
                if storedType == b'i' && r#type == b'f' {
                    let integer = *(value as *const i32);
                    *(value as *mut f32) = integer as f32;
                }
            } else if r#type == b'i' {
                let real = *(value as *const f32);
                *(value as *mut i32) = real as i32;
            }
        }
        0
    }

    pub unsafe fn EnterFrame(&mut self, localBytes: i32) -> i32 {
        let previousTop = self.stackTop;
        let nativeBits = (previousTop as u32).wrapping_add(localBytes as u32);
        let localTop = nativeBits as i32;
        if localTop >= 0x1000 || localTop < 0 {
            return -1;
        }
        self.stackTop = localTop;
        let afterSavedBits = (self.stackTop as u32)
            .wrapping_add(core::mem::size_of::<EclVmStackSavedWordView>() as u32);
        if (afterSavedBits as i32) < 0x1000 {
            let off = self.stackTop as u32 as usize;
            if off + 4 <= self.data.len() {
                *(self.data.as_mut_ptr().add(off) as *mut i32) = self.frameBase;
                self.stackTop = afterSavedBits as i32;
            }
        }
        self.frameBase = previousTop;
        0
    }

    pub unsafe fn LeaveFrame(&mut self) -> i32 {
        let previousFrame = self.frameBase;
        let topMinus = (self.stackTop as u32)
            .wrapping_sub(core::mem::size_of::<EclVmStackSavedWordView>() as u32)
            as i32;
        if topMinus >= 0 {
            self.stackTop = topMinus;
            let off = self.stackTop as u32 as usize;
            if off + 4 <= self.data.len() {
                self.frameBase = *(self.data.as_ptr().add(off) as *const i32);
            }
        }
        self.stackTop = previousFrame;
        0
    }

    pub unsafe fn PopWord(&mut self, destination: *mut c_void) -> bool {
        let wordBytes = core::mem::size_of::<i32>() as i32;
        if self.stackTop - wordBytes >= 0 {
            self.stackTop -= wordBytes;
            let off = self.stackTop as u32 as usize;
            if off + 4 <= self.data.len() {
                let word = *(self.data.as_ptr().add(off) as *const u32);
                *(destination as *mut u32) = word;
                return true;
            }
        }
        false
    }

    pub unsafe fn PopInt(&mut self, destination: *mut i32) {
        if self.PopWord(destination as *mut c_void) {
            self.stackTop -= core::mem::size_of::<EclVmStackTypeSlotView>() as i32;
            if self.stackTop < 0 {
                return;
            }
            let tag = self.data[self.stackTop as usize];
            if tag == b'f' {
                let sourceValue = *(destination as *const f32);
                *destination = sourceValue as i32;
            }
        }
    }

    pub unsafe fn PopFloat(&mut self, destination: *mut f32) {
        if self.PopWord(destination as *mut c_void) {
            self.stackTop -= core::mem::size_of::<EclVmStackTypeSlotView>() as i32;
            if self.stackTop < 0 {
                return;
            }
            let tag = self.data[self.stackTop as usize];
            if tag == b'f' {
                // Already in the requested representation.
            } else if tag == b'i' {
                let sourceValue = *(destination as *const i32);
                *destination = sourceValue as f32;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// EclVmContext
// ---------------------------------------------------------------------------

impl EclVmContext {
    pub unsafe fn ReadIntValue(&mut self, flagIndex: u32, mut value: i32) -> i32 {
        if ecl_is_operand_indirect(self.instruction, flagIndex) {
            if value >= 0 {
                let off = (self.stack.frameBase as u32).wrapping_add(value as u32) as usize;
                return *(self.stack.data.as_ptr().add(off) as *const i32);
            }
            if value == -1 {
                self.stack.Pop(
                    b'i',
                    4,
                    &mut value as *mut i32 as *mut c_void,
                );
            } else {
                return ecl_host_read_int(self.host, value);
            }
        }
        value
    }

    pub unsafe fn ReadInt(&mut self, mut index: u32) -> i32 {
        if ecl_is_operand_indirect(self.instruction, index) {
            let value = ecl_operand_int(self.instruction, index);
            if value >= 0 {
                let off = (self.stack.frameBase as u32).wrapping_add(value as u32) as usize;
                return *(self.stack.data.as_ptr().add(off) as *const i32);
            }
            if value == -1 {
                let topBits = (self.stack.stackTop as u32).wrapping_sub(4);
                if (topBits as i32) >= 0 {
                    self.stack.stackTop = (self.stack.stackTop as u32).wrapping_sub(4) as i32;
                    let off1 = self.stack.stackTop as u32 as usize;
                    let popped = *(self.stack.data.as_ptr().add(off1) as *const u32);
                    index = popped;
                    self.stack.stackTop = (self.stack.stackTop as u32).wrapping_sub(4) as i32;
                    if self.stack.stackTop < 0 {
                        return index as i32;
                    }
                    let off2 = self.stack.stackTop as usize;
                    if *self.stack.data.as_ptr().add(off2) == b'f' {
                        return f32::from_bits(index) as i32;
                    }
                    return index as i32;
                }
                return index as i32;
            }
            return ecl_host_read_int(self.host, value);
        }
        ecl_operand_int(self.instruction, index)
    }

    pub unsafe fn ReadFloatValue(context: *mut EclVmContext, flagIndex: u32, mut value: f32) -> f32 {
        if ecl_is_operand_indirect((*context).instruction, flagIndex) {
            if value >= 0.0f32 {
                let off = ((*context).stack.frameBase as u32)
                    .wrapping_add((value as i32) as u32) as usize;
                return *((*context).stack.data.as_ptr().add(off) as *const f32);
            }
            if value == -1.0f32 {
                (*context).stack.Pop(
                    b'f',
                    4,
                    &mut value as *mut f32 as *mut c_void,
                );
            } else {
                return ecl_host_read_float((*context).host, value as i32);
            }
        }
        value
    }

    pub unsafe fn ReadFloat(&mut self, index: u32) -> f32 {
        if ecl_is_operand_indirect(self.instruction, index) {
            let operand = ecl_operand_float(self.instruction, index);
            if operand >= 0.0f32 {
                let off = (self.stack.frameBase as u32)
                    .wrapping_add((operand as i32) as u32) as usize;
                return *(self.stack.data.as_ptr().add(off) as *const f32);
            }
            if operand == -1.0f32 {
                let mut result: f32 = 0.0f32;
                self.stack.Pop(
                    b'f',
                    4,
                    &mut result as *mut f32 as *mut c_void,
                );
                return result;
            }
            return ecl_host_read_float(self.host, operand as i32);
        }
        ecl_operand_float(self.instruction, index)
    }

    pub unsafe fn ResolveInt(&mut self, index: u32) -> *mut i32 {
        if ecl_is_operand_indirect(self.instruction, index) {
            let value = ecl_operand_int(self.instruction, index);
            if value >= 0 {
                let off = (self.stack.frameBase as u32).wrapping_add(value as u32) as usize;
                return self.stack.data.as_mut_ptr().add(off) as *mut i32;
            }
            return ecl_host_resolve_int(self.host, value);
        }
        null_mut()
    }

    pub unsafe fn ResolveFloat(&mut self, index: u32) -> *mut f32 {
        if ecl_is_operand_indirect(self.instruction, index) {
            let operand = ecl_operand_float(self.instruction, index);
            if operand >= 0.0f32 {
                let off = (self.stack.frameBase as u32)
                    .wrapping_add((operand as i32) as u32) as usize;
                return self.stack.data.as_mut_ptr().add(off) as *mut f32;
            }
            return ecl_host_resolve_float(self.host, operand as i32);
        }
        null_mut()
    }

    pub unsafe fn StartSubroutine(
        &mut self,
        caller: *mut EclVmContext,
        firstArgument: u32,
    ) -> i32 {
        let destination: *mut EclVmContext = self;
        let callerInstruction: *mut *mut EclVmInstruction =
            core::ptr::addr_of_mut!((*caller).instruction);
        let call: *mut EclVmInstruction = *callerInstruction;
        let inlineBytes = (*call).operands.callOperands.inlineNameBytes;
        let mut metadataOffset: i32 = inlineBytes + (firstArgument as i32) * 4 + 4;
        let mut preservedValue: i32 = 0;
        let previousTop = (*destination).stack.stackTop;
        let mut argumentOffset: i32 = (previousTop as u32).wrapping_add(8) as i32;

        if previousTop == 0 {
            (*destination).stack.Push(
                0,
                4,
                &preservedValue as *const i32 as *const c_void,
            );
            argumentOffset = 12;
        }

        let operandCount = (**callerInstruction).operandCount as i32;
        let mut argumentIndex: i32 = firstArgument as i32 + 1;
        while argumentIndex < operandCount {
            let argPtr = ecl_operand_base(*callerInstruction)
                .wrapping_add(metadataOffset as u32 as usize);
            let sourceType = *argPtr;
            if sourceType == b'f' || sourceType == b'g' {
                let wordIndex = ((metadataOffset + 4) as u32) >> 2;
                let raw = ecl_operand_float(*callerInstruction, wordIndex);
                let resolved = EclVmContext::ReadFloatValue(
                    caller,
                    argumentIndex as u32,
                    raw,
                );
                let destinationType = *argPtr.add(1);
                let dataPtr = (*destination)
                    .stack
                    .data
                    .as_mut_ptr()
                    .add(argumentOffset as u32 as usize);
                if destinationType == b'f' {
                    *(dataPtr as *mut f32) = resolved;
                } else {
                    *(dataPtr as *mut i32) = resolved as i32;
                }
            } else {
                let operand = ((metadataOffset + 4) as u32) >> 2;
                let raw = ecl_operand_int(*callerInstruction, operand);
                let resolved = (*caller).ReadIntValue(argumentIndex as u32, raw);
                let destinationType = *argPtr.add(1);
                let dataPtr = (*destination)
                    .stack
                    .data
                    .as_mut_ptr()
                    .add(argumentOffset as u32 as usize);
                if destinationType == b'f' {
                    *(dataPtr as *mut f32) = resolved as f32;
                } else {
                    *(dataPtr as *mut i32) = resolved;
                }
            }
            argumentIndex += 1;
            metadataOffset += 8;
            argumentOffset += 4;
        }

        let frameCaller = caller;
        if previousTop != 0 {
            (*destination).stack.Pop(
                0,
                4,
                &mut preservedValue as *mut i32 as *mut c_void,
            );
            (*destination).stack.stackTop = previousTop;
            let savedOff = (previousTop as u32).wrapping_sub(4) as usize;
            *( (*destination).stack.data.as_mut_ptr().add(savedOff) as *mut i32 ) =
                preservedValue;
            (*destination).stack.Push(
                0,
                4,
                &(*frameCaller).currentTime as *const f32 as *const c_void,
            );
            let pointerSize = core::mem::size_of::<*mut EclVmInstruction>() as i32;
            (*destination).stack.Push(
                0,
                pointerSize,
                callerInstruction as *const c_void,
            );
        } else {
            preservedValue = 0;
            (*destination).stack.stackTop = 4;
            (*destination).stack.Push(
                0,
                4,
                &preservedValue as *const i32 as *const c_void,
            );
            (*destination).stack.Push(
                0,
                4,
                &preservedValue as *const i32 as *const c_void,
            );
        }

        let previousContext = (*(*frameCaller).host).activeContext;
        (*(*frameCaller).host).activeContext = destination;
        let host = (*frameCaller).host;
        let subroutineName = ecl_operand_base(*callerInstruction).wrapping_add(4) as *const u8;
        let found = (*(*host).scriptDatabase).FindSubroutine(subroutineName);
        (*(*host).activeContext).instruction = found;
        (*(*host).activeContext).currentTime = 0.0f32;
        if (*(*host).activeContext).instruction.is_null() {
            crate::Diag::hit(&crate::Diag::MISSING_SUBS);
            *callerInstruction = null_mut();
            return -1;
        }
        (*(*caller).host).activeContext = previousContext;
        0
    }

    pub unsafe fn Run(&mut self, timeDelta: f32) -> i32 {
        if self.instruction.is_null() {
            return -1;
        }
        let ctx: *mut EclVmContext = core::ptr::from_mut(self);
        let instructionCursor = core::ptr::addr_of_mut!((*self).instruction);
        let mut steps: u32 = 0;
        while ((**instructionCursor).time as f32) <= self.currentTime {
            steps = steps.wrapping_add(1);
            if steps > 5000 {
                let cur = **instructionCursor;
                g_EclVmBudgetHit = g_EclVmBudgetHit.wrapping_add(1);
                g_EclVmBudgetPc = *instructionCursor as usize;
                g_EclVmBudgetTime = self.currentTime;
                g_EclVmBudgetContext = ctx;
                g_EclVmBudgetHost = self.host;
                g_EclVmBudgetOpcode = cur.opcode;
                g_EclVmBudgetInstrTime = cur.time;
                g_EclVmBudgetDiff = cur.difficultyMask;
                g_EclVmBudgetCurTime = self.currentTime;
                let base = self.stack.frameBase as usize;
                for i in 0..8usize {
                    g_EclVmBudgetLocal[i] = if base + i * 4 + 4 <= self.stack.data.len() {
                        *(self.stack.data.as_ptr().add(base + i * 4) as *const i32)
                    } else { 0 };
                }
                break;
            }
            let current = *instructionCursor;
            if (self.difficultyMask & (*current).difficultyMask) != 0 {
                match (*current).opcode {
                    ECL_VM_NOP => {}
                    ECL_VM_TERMINATE => {
                        *instructionCursor = null_mut();
                        return -1;
                    }
                    ECL_VM_RETURN => {
                        self.stack.LeaveFrame();
                        if self.stack.stackTop == 0 {
                            *instructionCursor = null_mut();
                            return -1;
                        }
                        self.stack.PopWord(instructionCursor as *mut c_void);
                        self.stack.PopWord(&mut self.currentTime as *mut f32 as *mut c_void);
                        if (*instructionCursor).is_null() {
                            return -1;
                        }
                    }
                    ECL_VM_SPAWN_THREAD => {
                        (*self.host).SpawnThread(-1, 0);
                    }
                    ECL_VM_STOP_ALL_THREADS => {
                        (*self.host).StopAllThreads();
                    }
                    ECL_VM_SPAWN_THREAD_WITH_ID => {
                        let inlineBytes = (*current).operands.spawnThreadOperands.inlineBytes;
                        let wordIndex = ((inlineBytes as u32).wrapping_add(4)) >> 2;
                        let raw = ecl_operand_int(current, wordIndex);
                        let threadId = self.ReadIntValue(1, raw);
                        (*self.host).SpawnThread(threadId, 1);
                    }
                    ECL_VM_STOP_THREAD => {
                        let threadId = self.ReadInt(0);
                        let thread = (*self.host).FindThread(threadId);
                        if !thread.is_null() {
                            (*(*thread).context).instruction = null_mut();
                        }
                    }
                    ECL_VM_SET_THREAD_FLAG => {
                        let threadId = self.ReadInt(0);
                        let thread = (*self.host).FindThread(threadId);
                        if !thread.is_null() {
                            (*(*thread).context).set_threadFlag0(1);
                        }
                    }
                    ECL_VM_CLEAR_THREAD_FLAG => {
                        let threadId = self.ReadInt(0);
                        let thread = (*self.host).FindThread(threadId);
                        if !thread.is_null() {
                            (*(*thread).context).set_threadFlag0(0);
                        }
                    }
                    ECL_VM_SET_THREAD_CONTROL => {
                        let threadId = self.ReadInt(0);
                        let thread = (*self.host).FindThread(threadId);
                        if !thread.is_null() {
                            let control = self.ReadInt(1);
                            (*(*thread).context).threadControl = control;
                        }
                    }
                    ECL_VM_CALL => {
                        if (*ctx).StartSubroutine(ctx, 0) != 0 {
                            return -1;
                        }
                        continue;
                    }
                    ECL_VM_JUMP_IF_TRUE => {
                        let mut condition: i32 = 0;
                        ecl_pop_int(ctx, &mut condition);
                        if condition != 0 {
                            let branch = *instructionCursor;
                            self.currentTime =
                                (*branch).operands.jumpOperands.targetTime as f32;
                            *instructionCursor = ((branch as *mut u8).wrapping_offset(
                                (*branch).operands.jumpOperands.instructionByteOffset as isize,
                            )) as *mut EclVmInstruction;
                            continue;
                        }
                    }
                    ECL_VM_JUMP_IF_FALSE => {
                        let mut condition: i32 = 0;
                        ecl_pop_int(ctx, &mut condition);
                        if condition == 0 {
                            let branch = *instructionCursor;
                            self.currentTime =
                                (*branch).operands.jumpOperands.targetTime as f32;
                            *instructionCursor = ((branch as *mut u8).wrapping_offset(
                                (*branch).operands.jumpOperands.instructionByteOffset as isize,
                            )) as *mut EclVmInstruction;
                            continue;
                        }
                    }
                    ECL_VM_JUMP => {
                        let branch = *instructionCursor;
                        self.currentTime =
                            (*branch).operands.jumpOperands.targetTime as f32;
                        *instructionCursor = ((branch as *mut u8).wrapping_offset(
                            (*branch).operands.jumpOperands.instructionByteOffset as isize,
                        )) as *mut EclVmInstruction;
                        continue;
                    }
                    ECL_VM_SUBTRACT_TIME => {
                        let value = self.ReadInt(0);
                        self.currentTime -= value as f32;
                    }
                    ECL_VM_ENTER_FRAME => {
                        let value = self.ReadInt(0);
                        self.stack.EnterFrame(value);
                    }
                    ECL_VM_LEAVE_FRAME => {
                        self.stack.LeaveFrame();
                    }
                    ECL_VM_PUSH_INT => {
                        let value = self.ReadInt(0);
                        self.stack.Push(
                            b'i',
                            4,
                            &value as *const i32 as *const c_void,
                        );
                    }
                    ECL_VM_STORE_INT => {
                        let destination = self.ResolveInt(0);
                        if !destination.is_null() {
                            self.stack.PopInt(destination);
                        }
                    }
                    ECL_VM_PUSH_FLOAT => {
                        let value = self.ReadFloat(0);
                        self.stack.Push(
                            b'f',
                            4,
                            &value as *const f32 as *const c_void,
                        );
                    }
                    ECL_VM_STORE_FLOAT => {
                        let destination = self.ResolveFloat(0);
                        if !destination.is_null() {
                            self.stack.PopFloat(destination);
                        }
                    }
                    ECL_VM_ADD_INT => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        left = (left as u32).wrapping_add(right as u32) as i32;
                        ecl_push_int(ctx, left);
                    }
                    ECL_VM_SUBTRACT_INT => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        left = (left as u32).wrapping_sub(right as u32) as i32;
                        ecl_push_int(ctx, left);
                    }
                    ECL_VM_MULTIPLY_INT => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        left = (left as u32).wrapping_mul(right as u32) as i32;
                        ecl_push_int(ctx, left);
                    }
                    ECL_VM_DIVIDE_INT => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        left = left / right;
                        ecl_push_int(ctx, left);
                    }
                    ECL_VM_MODULO_INT => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        left = left % right;
                        ecl_push_int(ctx, left);
                    }
                    ECL_VM_ADD_FLOAT => {
                        let mut right: f32 = 0.0;
                        ecl_pop_float(ctx, &mut right);
                        let mut left: f32 = 0.0;
                        ecl_pop_float(ctx, &mut left);
                        left = left + right;
                        self.stack.Push(
                            b'f',
                            4,
                            &left as *const f32 as *const c_void,
                        );
                    }
                    ECL_VM_SUBTRACT_FLOAT => {
                        let mut right: f32 = 0.0;
                        ecl_pop_float(ctx, &mut right);
                        let mut left: f32 = 0.0;
                        ecl_pop_float(ctx, &mut left);
                        left = left - right;
                        self.stack.Push(
                            b'f',
                            4,
                            &left as *const f32 as *const c_void,
                        );
                    }
                    ECL_VM_MULTIPLY_FLOAT => {
                        let mut right: f32 = 0.0;
                        ecl_pop_float(ctx, &mut right);
                        let mut left: f32 = 0.0;
                        ecl_pop_float(ctx, &mut left);
                        left = left * right;
                        self.stack.Push(
                            b'f',
                            4,
                            &left as *const f32 as *const c_void,
                        );
                    }
                    ECL_VM_DIVIDE_FLOAT => {
                        let mut right: f32 = 0.0;
                        ecl_pop_float(ctx, &mut right);
                        let mut left: f32 = 0.0;
                        ecl_pop_float(ctx, &mut left);
                        left = left / right;
                        self.stack.Push(
                            b'f',
                            4,
                            &left as *const f32 as *const c_void,
                        );
                    }
                    ECL_VM_EQUAL_INT => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        let result = if left == right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_NOT_EQUAL_INT => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        let result = if left != right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_LESS_INT => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        let result = if left < right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_LESS_EQUAL_INT => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        let result = if left <= right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_GREATER_INT => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        let result = if left > right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_GREATER_EQUAL_INT => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        let result = if left >= right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_NOT_INT => {
                        let mut value: i32 = 0;
                        ecl_pop_int(ctx, &mut value);
                        let result = if value == 0 { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_EQUAL_FLOAT => {
                        let mut right: f32 = 0.0;
                        ecl_pop_float(ctx, &mut right);
                        let mut left: f32 = 0.0;
                        ecl_pop_float(ctx, &mut left);
                        let result = if left == right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_NOT_EQUAL_FLOAT => {
                        let mut right: f32 = 0.0;
                        ecl_pop_float(ctx, &mut right);
                        let mut left: f32 = 0.0;
                        self.stack.PopFloat(&mut left);
                        let result = if left != right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_LESS_FLOAT => {
                        let mut right: f32 = 0.0;
                        self.stack.PopFloat(&mut right);
                        let mut left: f32 = 0.0;
                        self.stack.PopFloat(&mut left);
                        let result = if left < right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_LESS_EQUAL_FLOAT => {
                        let mut right: f32 = 0.0;
                        self.stack.PopFloat(&mut right);
                        let mut left: f32 = 0.0;
                        self.stack.PopFloat(&mut left);
                        let result = if left <= right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_GREATER_FLOAT => {
                        let mut right: f32 = 0.0;
                        self.stack.PopFloat(&mut right);
                        let mut left: f32 = 0.0;
                        self.stack.PopFloat(&mut left);
                        let result = if left > right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_GREATER_EQUAL_FLOAT => {
                        let mut right: f32 = 0.0;
                        self.stack.PopFloat(&mut right);
                        let mut left: f32 = 0.0;
                        self.stack.PopFloat(&mut left);
                        let result = if left >= right { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_NOT_FLOAT => {
                        let mut value: f32 = 0.0;
                        ecl_pop_float(ctx, &mut value);
                        let result = if value == 0.0 { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_LOGICAL_OR => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        let result = if left != 0 || right != 0 { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_LOGICAL_AND => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        let result = if left != 0 && right != 0 { 1 } else { 0 };
                        ecl_push_int(ctx, result);
                    }
                    ECL_VM_BITWISE_XOR => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        ecl_push_int(ctx, left ^ right);
                    }
                    ECL_VM_BITWISE_OR => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        ecl_push_int(ctx, left | right);
                    }
                    ECL_VM_BITWISE_AND => {
                        let mut right: i32 = 0;
                        ecl_pop_int(ctx, &mut right);
                        let mut left: i32 = 0;
                        ecl_pop_int(ctx, &mut left);
                        ecl_push_int(ctx, left & right);
                    }
                    ECL_VM_NEGATE_INT => {
                        let mut value: i32 = 0;
                        ecl_pop_int(ctx, &mut value);
                        value = 0u32.wrapping_sub(value as u32) as i32;
                        ecl_push_int(ctx, value);
                    }
                    ECL_VM_NEGATE_FLOAT_STORAGE => {
                        let mut word: f32 = 0.0;
                        ecl_pop_float(ctx, &mut word);
                        let bits = 0u32.wrapping_sub(word.to_bits());
                        let out = f32::from_bits(bits);
                        self.stack.Push(
                            b'f',
                            4,
                            &out as *const f32 as *const c_void,
                        );
                    }
                    ECL_VM_POST_DECREMENT_INT => {
                        let originalValue = self.ReadInt(0);
                        let destination = self.ResolveInt(0);
                        if !destination.is_null() {
                            *destination = (originalValue as u32).wrapping_sub(1) as i32;
                        }
                        ecl_push_int(ctx, originalValue);
                    }
                    ECL_VM_SINE => {
                        let mut angle: f32 = 0.0;
                        ecl_pop_float(ctx, &mut angle);
                        let result = (angle as f64).sin() as f32;
                        self.stack.Push(
                            b'f',
                            4,
                            &result as *const f32 as *const c_void,
                        );
                    }
                    ECL_VM_COSINE => {
                        let mut angle: f32 = 0.0;
                        ecl_pop_float(ctx, &mut angle);
                        let result = (angle as f64).cos() as f32;
                        self.stack.Push(
                            b'f',
                            4,
                            &result as *const f32 as *const c_void,
                        );
                    }
                    ECL_VM_POLAR_TO_CARTESIAN => {
                        // Original argument order: magnitude is popped first.
                        let magnitude = self.ReadFloat(3);
                        let angle = crate::EnemyMotion::EnemyWrapAngle(self.ReadFloat(2));
                        let vector = EclVmPolarVectorView::from_angle_magnitude(angle, magnitude);
                        let x = self.ResolveFloat(0);
                        if !x.is_null() {
                            *x = vector.x;
                        }
                        let y = self.ResolveFloat(1);
                        if !y.is_null() {
                            *y = vector.y;
                        }
                    }
                    ECL_VM_LENGTH_SQUARED => {
                        let x = self.ReadFloat(1);
                        let y = self.ReadFloat(2);
                        let destination = self.ResolveFloat(0);
                        if !destination.is_null() {
                            *destination = y * y + x * x;
                        }
                    }
                    ECL_VM_NORMALIZE_ANGLE => {
                        let destination = self.ResolveFloat(0);
                        let value = self.ReadFloat(0);
                        let wrapped = crate::EnemyMotion::EnemyWrapAngle(value);
                        if !destination.is_null() {
                            *destination = wrapped;
                        }
                    }
                    ECL_VM_POINT_ANGLE => {
                        let x = self.ReadFloat(2) - self.ReadFloat(0);
                        let y = self.ReadFloat(3) - self.ReadFloat(1);
                        let angle = (y as f64).atan2(x as f64) as f32;
                        let destination = self.ResolveFloat(0);
                        if !destination.is_null() {
                            *destination = angle;
                        }
                    }
                    ECL_VM_EVALUATE_FORMAT_OPERANDS => {
                        let operandsBase = ecl_operand_base(current);
                        let mut cursor = operandsBase.wrapping_add(4) as *const u8;
                        let mut argumentIndex: u32 = 0;
                        loop {
                            let mut p = cursor;
                            let mut percent: *const u8 = core::ptr::null();
                            loop {
                                let c = *p;
                                if c == 0 {
                                    break;
                                }
                                if c == b'%' {
                                    percent = p;
                                    break;
                                }
                                p = p.add(1);
                            }
                            if percent.is_null() {
                                break;
                            }
                            let spec = *percent.add(1);
                            match spec {
                                b'%' => {
                                    // EclDebugTrace(scratch) is a no-op in retail.
                                }
                                b'd' | b'f' => {
                                    ecl_trace_format_argument(self, argumentIndex);
                                    argumentIndex = argumentIndex.wrapping_add(1);
                                }
                                _ => {}
                            }
                            cursor = percent.add(2);
                        }
                    }
                    _ => {
                        if (*self.host).DispatchEclInstruction() == -1 {
                            return 0;
                        }
                    }
                }
            }

            let instr = (*self).instruction;
            if instr.is_null() {
                return -1;
            }
            let size = (*instr).size as u32;
            (*self).instruction =
                (instr as *mut u8).wrapping_add(size as usize) as *mut EclVmInstruction;
        }

        self.currentTime += timeDelta;
        0
    }
}

struct EclVmPolarVectorView {
    x: f32,
    y: f32,
}

impl EclVmPolarVectorView {
    fn from_angle_magnitude(angle: f32, magnitude: f32) -> Self {
        let a = angle as f64;
        let m = magnitude as f64;
        Self {
            x: (a.cos() * m) as f32,
            y: (a.sin() * m) as f32,
        }
    }
}

// Disabled scalar trace sink (the retail EclDebugTrace body is empty); the
// argument evaluation itself remains observable through stack reads.
unsafe fn ecl_trace_format_argument(vm: *mut EclVmContext, argumentIndex: u32) {
    let instruction = (*vm).instruction;
    if instruction.is_null() {
        return;
    }
    let operandsBase = ecl_operand_base(instruction);
    let inlineBytes = *(operandsBase as *const i32);
    let argumentPtr = operandsBase
        .wrapping_add(4)
        .wrapping_add(inlineBytes as u32 as usize)
        .wrapping_add(argumentIndex.wrapping_mul(8) as usize);
    let argumentType = *argumentPtr;
    let wordIndex = ((inlineBytes / 4) as u32)
        .wrapping_add(2)
        .wrapping_add(argumentIndex.wrapping_mul(2));
    if argumentType == b'f' || argumentType == b'g' {
        let raw = ecl_operand_float(instruction, wordIndex);
        let _ = EclVmContext::ReadFloatValue(vm, argumentIndex.wrapping_add(1), raw);
    } else {
        let raw = ecl_operand_int(instruction, wordIndex);
        let _ = (*vm).ReadIntValue(argumentIndex.wrapping_add(1), raw);
    }
}

// ---------------------------------------------------------------------------
// EclVmScriptDatabase
// ---------------------------------------------------------------------------

unsafe fn ecl_alloc_subroutine_entries(count: usize) -> *mut EclVmSubroutineEntry {
    if count == 0 {
        return null_mut();
    }
    let layout = std::alloc::Layout::array::<EclVmSubroutineEntry>(count).unwrap();
    let ptr = std::alloc::alloc(layout) as *mut EclVmSubroutineEntry;
    if ptr.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    ptr
}

unsafe fn ecl_free_subroutine_entries(ptr: *mut EclVmSubroutineEntry, count: usize) {
    if !ptr.is_null() && count != 0 {
        let layout = std::alloc::Layout::array::<EclVmSubroutineEntry>(count).unwrap();
        std::alloc::dealloc(ptr as *mut u8, layout);
    }
}

#[inline]
fn ecl_subroutine_at_word(
    base: *mut EclVmSubroutineEntry,
    index: i32,
) -> *mut EclVmSubroutineEntry {
    (base as *mut u8)
        .wrapping_add(
            (index as u32 as usize).wrapping_mul(core::mem::size_of::<EclVmSubroutineEntry>()),
        ) as *mut EclVmSubroutineEntry
}

impl EclVmScriptDatabase {
    pub unsafe fn AddScriptData(&mut self, scriptData: *mut c_void) -> i32 {
        const SCPT_MAGIC: u32 = 0x54504353;
        if self.fileCount < 0 || (self.fileCount as usize) >= self.files.len() {
            return -1;
        }
        self.files[self.fileCount as usize] = scriptData as *mut EclVmScriptFileHeader;
        let file = self.files[self.fileCount as usize];
        if (*file).magic != SCPT_MAGIC {
            self.files[self.fileCount as usize] = null_mut();
            return -1;
        }
        if (*file).version != 1 {
            self.files[self.fileCount as usize] = null_mut();
            return -1;
        }
        let dataBase = (file as *mut u8).wrapping_add(
            ((*file).includeLength as u32) as usize
                + core::mem::size_of::<EclVmScriptFileHeader>(),
        );
        let data = dataBase as *mut i32;
        let mut names = data.add((*file).subroutineCount as usize) as *const u8;
        let oldEntries = self.subroutines;
        let oldCount = self.subroutineCount;
        let added = (*file).subroutineCount as i32;
        self.subroutineCount += added;
        let newCount = self.subroutineCount;
        let newEntries = ecl_alloc_subroutine_entries(newCount as usize);
        self.subroutines = newEntries;

        if oldEntries.is_null() {
            let mut index: i32 = 0;
            let mut dataCursor = data;
            while index < newCount {
                let entry = newEntries.add(index as usize);
                (*entry).header =
                    (file as *mut u8).wrapping_add(*dataCursor as u32 as usize);
                (*entry).name = names;
                names = names.add(ecl_cstr_len(names) + 1);
                dataCursor = dataCursor.add(1);
                index += 1;
            }
        } else {
            let sub = added;
            let mut kept = newCount - sub;
            core::ptr::copy_nonoverlapping(oldEntries, newEntries, kept as usize);
            ecl_free_subroutine_entries(oldEntries, oldCount as usize);
            let mut dataCursor = data;
            let mut merged: i32 = 0;
            while merged < sub {
                let mut index: i32 = 0;
                while index < kept {
                    if ecl_cstr_cmp(names, (*newEntries.add(index as usize)).name) <= 0 {
                        break;
                    }
                    index += 1;
                }
                let mut i = newCount - 1;
                while i > index {
                    core::ptr::copy_nonoverlapping(
                        newEntries.add((i - 1) as usize),
                        newEntries.add(i as usize),
                        1,
                    );
                    i -= 1;
                }
                let entry = newEntries.add(index as usize);
                (*entry).header =
                    (file as *mut u8).wrapping_add(*dataCursor as u32 as usize);
                (*entry).name = names;
                names = names.add(ecl_cstr_len(names) + 1);
                dataCursor = dataCursor.add(1);
                kept += 1;
                merged += 1;
            }
        }

        let registered = self.fileCount;
        self.fileCount += 1;
        if (*self.files[registered as usize]).includeLength != 0 {
            let includePtr = (self.files[registered as usize] as *mut u8)
                .wrapping_add(core::mem::size_of::<EclVmScriptFileHeader>());
            ecl_load_package(self as *mut EclVmScriptDatabase, includePtr);
        }
        registered
    }

    pub unsafe fn FindSubroutine(&mut self, name: *const u8) -> *mut EclVmInstruction {
        let mut lower: i32 = 0;
        let mut upper: i32 = (self.subroutineCount as u32).wrapping_sub(1) as i32;
        while lower <= upper {
            let difference = (upper as u32).wrapping_sub(lower as u32) as i32;
            let middle = ((difference / 2) as u32).wrapping_add(lower as u32) as i32;
            let mid = ecl_subroutine_at_word(self.subroutines, middle);
            let comparison = ecl_cstr_cmp(name, (*mid).name);
            if comparison == 0 {
                return ((*mid).header as *mut u8).wrapping_add(0x10) as *mut EclVmInstruction;
            }
            if comparison < 0 {
                upper = (middle as u32).wrapping_sub(1) as i32;
            } else {
                lower = (middle as u32).wrapping_add(1) as i32;
            }
        }
        null_mut()
    }
}

// ---------------------------------------------------------------------------
// EclVmHost and EnemyRunEcl
// ---------------------------------------------------------------------------

impl EclVmHost {
    pub unsafe fn Run(&mut self, timeDelta: f32) -> i32 {
        let mut first = true;
        let mut node: *mut EclVmThreadNode = core::ptr::addr_of_mut!(self.threadList);
        while !node.is_null() {
            let next = (*node).next;
            self.activeContext = (*node).context;
            if first {
                if (*self.activeContext).Run(timeDelta) != 0 {
                    return -1;
                }
                first = false;
            } else if (*self.activeContext).Run(timeDelta) != 0 {
                drop(Box::from_raw(self.activeContext));
                if !(*node).next.is_null() {
                    (*(*node).next).previous = (*node).previous;
                }
                if !(*node).previous.is_null() {
                    (*(*node).previous).next = (*node).next;
                }
                (*node).next = null_mut();
                (*node).previous = null_mut();
                drop(Box::from_raw(node));
            }
            node = next;
        }
        self.activeContext = core::ptr::addr_of_mut!(self.embeddedContext);
        0
    }

    pub unsafe fn SpawnThread(&mut self, threadId: i32, firstArgument: u32) {
        let context =
            Box::into_raw(Box::new(core::mem::zeroed::<EclVmContext>()));
        let node = Box::into_raw(Box::new(EclVmThreadNode::new()));

        (*context).threadId = threadId;
        (*context).host = self as *mut EclVmHost;
        (*context).currentTime = 0.0f32;
        (*context).instruction = null_mut();
        (*context).difficultyMask = (*self.activeContext).difficultyMask;

        let list: *mut EclVmThreadNode = core::ptr::addr_of_mut!(self.threadList);
        (*node).context = context;
        (*node).next = null_mut();
        (*node).previous = null_mut();
        if !(*list).next.is_null() {
            (*node).next = (*list).next;
            (*(*list).next).previous = node;
        }
        (*list).next = node;
        (*node).previous = list;

        crate::Diag::hit(&crate::Diag::THREADS);
        (*context).StartSubroutine(self.activeContext, firstArgument);
    }

    pub unsafe fn FindThread(&mut self, threadId: i32) -> *mut EclVmThreadNode {
        let mut node: *mut EclVmThreadNode = core::ptr::addr_of_mut!(self.threadList);
        while !node.is_null() {
            let context = (*node).context;
            if !context.is_null() && (*context).threadId == threadId {
                return node;
            }
            node = (*node).next;
        }
        null_mut()
    }

    pub unsafe fn StopAllThreads(&mut self) {
        let mut node = self.threadList.next;
        while !node.is_null() {
            let next = (*node).next;
            (*((*node).context)).instruction = null_mut();
            node = next;
        }
    }

    pub unsafe fn DispatchEclInstruction(&mut self) -> i32 {
        ecl_host_dispatch_instruction(self as *mut EclVmHost)
    }
}

// Enemy.cpp: EnemyRunEcl reinterprets the enemy owner as the shared EclVmHost
// prefix and runs its embedded context/thread list.
pub unsafe fn EnemyRunEcl(
    owner: *mut crate::Enemy::EnemyFullObjectView,
    timeDelta: f32,
) -> i32 {
    (owner as *mut EclVmHost as *mut EclVmHost)
        .as_mut()
        .map(|host| host.Run(timeDelta))
        .unwrap_or(-1)
}

#[cfg(test)]
mod eclvm_cpp_tests {
    use super::*;

    #[test]
    fn stack_push_pop_and_type_conversion() {
        unsafe {
            let mut stack = EclVmStackView::new();
            let value: i32 = 1234;
            assert_eq!(
                stack.Push(b'i', 4, &value as *const i32 as *const c_void),
                0
            );
            assert_eq!(stack.stackTop, 8);
            assert_eq!(stack.data[0], b'i');
            assert_eq!(stack.data[4], 0xd2);
            assert_eq!(stack.data[5], 0x04);

            // Pop as float converts the stored integer.
            let mut as_float: f32 = 0.0;
            assert_eq!(
                stack.Pop(b'f', 4, &mut as_float as *mut f32 as *mut c_void),
                0
            );
            assert_eq!(as_float, 1234.0);
            assert_eq!(stack.stackTop, 0);

            // Pop as int converts the stored float.
            let fval: f32 = 7.9;
            assert_eq!(
                stack.Push(b'f', 4, &fval as *const f32 as *const c_void),
                0
            );
            let mut as_int: i32 = 0;
            assert_eq!(
                stack.Pop(b'i', 4, &mut as_int as *mut i32 as *mut c_void),
                0
            );
            assert_eq!(as_int, 7);

            // Empty pop fails.
            assert_eq!(
                stack.Pop(b'i', 4, &mut as_int as *mut i32 as *mut c_void),
                -1
            );
        }
    }

    #[test]
    fn stack_enter_leave_frame_saves_base() {
        unsafe {
            let mut stack = EclVmStackView::new();
            let v1: i32 = 0x55;
            stack.Push(b'i', 4, &v1 as *const i32 as *const c_void);
            assert_eq!(stack.EnterFrame(8), 0);
            // frameBase records the stack top from before the frame (8).
            assert_eq!(stack.frameBase, 8);
            assert_eq!(stack.stackTop, 8 + 8 + 4);
            // Local word at frameBase+8 is addressable as a stack variable.
            let local: i32 = 99;
            *(stack.data.as_mut_ptr().add(8) as *mut i32) = local;
            assert_eq!(stack.LeaveFrame(), 0);
            assert_eq!(stack.frameBase, 0);
            assert_eq!(stack.stackTop, 8);
        }
    }

    #[test]
    fn script_database_add_and_find_subroutine() {
        unsafe {
            // Build a synthetic SCPT file: 0x24 header, then one 32-bit
            // instruction offset, then the NUL-terminated name, then a
            // subroutine stream (0x10 opaque bytes + instruction).
            let mut fileBytes = vec![0u8; 0x100];
            let base = fileBytes.as_mut_ptr();
            *(base as *mut u32) = 0x54504353; // "SCPT"
            *(base.add(4) as *mut u16) = 1; // version
            *(base.add(6) as *mut u16) = 0; // includeLength
            *(base.add(0x10) as *mut u16) = 1; // subroutineCount
            let dataOffset = 0x24usize;
            // Names start right after the 0x24 header + subroutineCount dwords.
            let nameOffset = 0x28usize;
            let streamOffset = 0x40usize;
            *(base.add(dataOffset) as *mut u32) = streamOffset as u32;
            let name = b"test_sub\0";
            core::ptr::copy_nonoverlapping(
                name.as_ptr(),
                base.add(nameOffset),
                name.len(),
            );
            // First instruction at stream + 0x10: NOP (time 0, size 8).
            let instr = base.add(streamOffset + 0x10) as *mut EclVmInstruction;
            (*instr).time = 0;
            (*instr).opcode = ECL_VM_NOP;
            (*instr).size = 8;

            let mut db: EclVmScriptDatabase = core::mem::zeroed();
            assert_eq!(db.AddScriptData(base as *mut c_void), 0);
            assert_eq!(db.fileCount, 1);
            assert_eq!(db.subroutineCount, 1);
            assert_eq!((*db.subroutines).name, base.add(nameOffset));
            assert_eq!((*db.subroutines).header, base.add(streamOffset));

            let found = db.FindSubroutine(b"test_sub\0".as_ptr());
            assert_eq!(found, base.add(streamOffset + 0x10) as *mut EclVmInstruction);
            assert!(db.FindSubroutine(b"missing\0".as_ptr()).is_null());

            // Invalid magic is rejected and the slot cleared.
            let mut bad = [0u8; 0x40];
            assert_eq!(db.AddScriptData(bad.as_mut_ptr() as *mut c_void), -1);
            assert_eq!(db.fileCount, 1);
            assert!(db.files[1].is_null());

            ecl_free_subroutine_entries(db.subroutines, db.subroutineCount as usize);
        }
    }

    #[test]
    fn run_pushes_and_adds_ints() {
        unsafe {
            // Program: PUSH_INT 7; PUSH_INT 5; ADD_INT; TERMINATE
            let stride = core::mem::size_of::<EclVmInstruction>();
            let mut code = [0u8; 0x100];
            let base = code.as_mut_ptr();
            let make = |offset: usize, opcode: i16, size: u16, arg: i32, argOffset4: bool| {
                let instr = base.add(offset) as *mut EclVmInstruction;
                (*instr).time = 0;
                (*instr).opcode = opcode;
                (*instr).size = size;
                (*instr).operandFlags = 0;
                (*instr).difficultyMask = 0xff;
                let word = ecl_operand_base(instr) as *mut i32;
                *word = arg;
                if argOffset4 {
                    *word.add(1) = arg;
                }
            };
            make(0, ECL_VM_PUSH_INT, stride as u16, 7, false);
            make(stride, ECL_VM_PUSH_INT, stride as u16, 5, false);
            make(2 * stride, ECL_VM_ADD_INT, stride as u16, 0, false);
            make(3 * stride, ECL_VM_TERMINATE, stride as u16, 0, false);

            let mut context: EclVmContext = core::mem::zeroed();
            context.instruction = base as *mut EclVmInstruction;
            context.currentTime = 0.0;
            context.difficultyMask = 0xff;
            // RUN: executes until TERMINATE returns -1.
            assert_eq!(context.Run(0.0), -1);

            // The sum 12 remains on the stack as an 'i' value.
            assert_eq!(context.stack.stackTop, 8);
            assert_eq!(context.stack.data[4..8], 12i32.to_le_bytes());
            // ADD_INT popped two values and pushed one, so one tag survives.
            assert_eq!(context.stack.data[0], b'i');
        }
    }

    #[test]
    fn run_jump_if_false_and_compare() {
        unsafe {
            // PUSH_INT 3; PUSH_INT 4; LESS_INT; JUMP_IF_FALSE +2*stride; PUSH_INT 1; TERMINATE
            let stride = core::mem::size_of::<EclVmInstruction>();
            let mut code = [0u8; 0x100];
            let base = code.as_mut_ptr();
            let make = |offset: usize, opcode: i16, size: u16, arg: i32| {
                let instr = base.add(offset) as *mut EclVmInstruction;
                (*instr).time = 0;
                (*instr).opcode = opcode;
                (*instr).size = size;
                (*instr).operandFlags = 0;
                (*instr).difficultyMask = 0xff;
                *(ecl_operand_base(instr) as *mut i32) = arg;
            };
            make(0, ECL_VM_PUSH_INT, stride as u16, 3);
            make(stride, ECL_VM_PUSH_INT, stride as u16, 4);
            make(2 * stride, ECL_VM_LESS_INT, stride as u16, 0);
            // JUMP_IF_FALSE at 3*stride: operands are {instructionByteOffset, targetTime}.
            let jump = base.add(3 * stride) as *mut EclVmInstruction;
            (*jump).time = 0;
            (*jump).opcode = ECL_VM_JUMP_IF_FALSE;
            (*jump).size = stride as u16;
            (*jump).operandFlags = 0;
            (*jump).difficultyMask = 0xff;
            let jumpOps = ecl_operand_base(jump) as *mut i32;
            *jumpOps = (2 * stride) as i32; // skip PUSH_INT 1 and land on TERMINATE
            *jumpOps.add(1) = 0;
            make(4 * stride, ECL_VM_PUSH_INT, stride as u16, 1);
            make(5 * stride, ECL_VM_TERMINATE, stride as u16, 0);

            let mut context: EclVmContext = core::mem::zeroed();
            context.instruction = base as *mut EclVmInstruction;
            context.difficultyMask = 0xff;
            assert_eq!(context.Run(0.0), -1);
            // 3 < 4 is true, so the branch is NOT taken and PUSH_INT 1 ran.
            assert_eq!(context.stack.stackTop, 8);
            assert_eq!(context.stack.data[4..8], 1i32.to_le_bytes());
        }
    }
}
