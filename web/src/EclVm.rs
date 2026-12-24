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
    pub scalarOperands: [EclVmScalar; 2],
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
}

impl EclVmStackView {
    // EclVmStackView() : stackTop(0), frameBase(0) {}
    // C++ leaves `data` uninitialized in the constructor; zeroed here.
    pub const fn new() -> Self {
        Self {
            data: [0u8; 0x1000],
            stackTop: 0,
            frameBase: 0,
        }
    }
}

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
