// Port of DecomphelpLeafTypes.hpp (types only).
//
// The matching generated file DecomphelpLeafAccessors.cpp (~261 KB, one
// accessor per leaf field of ~2000 structs) is intentionally NOT ported: it is
// machine-generated Ghidra/verifier glue for the 32-bit x86 calling convention
// and has no runtime role in the web/Rust port. If a leaf accessor is ever
// needed at runtime it should be written by hand where it is used.

// uintptr_t for the generated leaf accessors (they cast pointers to u32 for
// the x86 custom calling convention). Rust's usize has the target pointer
// width on both wasm32 and native hosts.
pub type uintptr_t = usize;

// 64-bit types for the generated leaf accessors (the original MSVC 13.10
// build had no <stdint.h> and used the __int64 extension). In Rust these map
// to the standard primitive types.
pub type uint64_t = core::primitive::u64;
pub type int64_t = core::primitive::i64;

pub type i8 = core::primitive::i8;
pub type u8 = core::primitive::u8;
pub type i16 = core::primitive::i16;
pub type u16 = core::primitive::u16;
pub type i32 = core::primitive::i32;
pub type u32 = core::primitive::u32;
pub type f32 = core::primitive::f32;
pub type f64 = core::primitive::f64;
pub type u64 = core::primitive::u64;
pub type i64 = core::primitive::i64;

// Ghidra renders the absolute-value idiom as ABS(). The header defines it as a
// macro; in Rust it is a generic function with the same name.
pub fn ABS<T>(v: T) -> T
where
    T: PartialOrd + Default + Copy + core::ops::Neg<Output = T>,
{
    if v < T::default() {
        -v
    } else {
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_alias_sizes_match() {
        assert_eq!(core::mem::size_of::<i8>(), 1);
        assert_eq!(core::mem::size_of::<u8>(), 1);
        assert_eq!(core::mem::size_of::<i16>(), 2);
        assert_eq!(core::mem::size_of::<u16>(), 2);
        assert_eq!(core::mem::size_of::<i32>(), 4);
        assert_eq!(core::mem::size_of::<u32>(), 4);
        assert_eq!(core::mem::size_of::<f32>(), 4);
        assert_eq!(core::mem::size_of::<f64>(), 8);
        assert_eq!(core::mem::size_of::<u64>(), 8);
        assert_eq!(core::mem::size_of::<i64>(), 8);
        assert_eq!(core::mem::size_of::<uint64_t>(), 8);
        assert_eq!(core::mem::size_of::<int64_t>(), 8);
        assert_eq!(core::mem::size_of::<uintptr_t>(), core::mem::size_of::<usize>());
    }

    #[test]
    fn abs_matches_conditional_macro() {
        assert_eq!(ABS(-5i32), 5);
        assert_eq!(ABS(5i64), 5);
        assert_eq!(ABS(0i16), 0);
        assert_eq!(ABS(-2.5f32), 2.5);
        assert_eq!(ABS(-2.5f64), 2.5);
    }
}
