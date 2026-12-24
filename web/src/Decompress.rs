// Port of Decompress.hpp + Decompress.cpp.
// LZSS decompressor with the fixed 0x2000-byte dictionary ring.

pub static mut g_DecompressionRing: [u8; 0x2000] = [0; 0x2000];

const LZSS_OFFSET_BITS: u32 = 13;
const LZSS_LENGTH_BITS: u32 = 4;
const LZSS_DICTSIZE: usize = 1usize << LZSS_OFFSET_BITS;
const LZSS_DICTSIZE_MASK: u32 = (LZSS_DICTSIZE as u32) - 1;

pub(crate) fn ring_read(index: usize) -> u8 {
    unsafe { g_DecompressionRing[index] }
}

pub(crate) fn ring_write(index: usize, value: u8) {
    unsafe {
        g_DecompressionRing[index] = value;
    }
}

pub fn DecompressData(
    input: &[u8],
    inputSize: i32,
    output: Option<Vec<u8>>,
    outputSize: i32,
) -> Option<Vec<u8>> {
    let input_size = inputSize.max(0) as usize;
    let output_size = outputSize.max(0) as usize;

    let mut out = match output {
        Some(mut buffer) => {
            if buffer.len() < output_size {
                buffer.resize(output_size, 0);
            }
            buffer
        }
        None => vec![0u8; output_size],
    };

    let mut inBitMask: u8 = 0x80;
    let mut currByte: u32 = 0;
    let mut input_pos: usize = 0;
    let mut out_pos: usize = 0;
    let mut dictionaryHead: u32 = 1;
    let mut inputBits: u32 = 0;
    let mut outputBitMask: u32 = 0;

    macro_rules! handle_fetch {
        () => {{
            if inBitMask == 0x80 {
                if input_pos >= input_size {
                    currByte = 0;
                } else {
                    currByte = input[input_pos] as u32;
                    input_pos += 1;
                }
            }
        }};
    }

    macro_rules! advance_read_head {
        () => {{
            inBitMask >>= 1;
            if inBitMask == 0 {
                inBitMask = 0x80;
            }
        }};
    }

    macro_rules! unpack_bit {
        () => {{
            handle_fetch!();
            inputBits = currByte & (inBitMask as u32);
            advance_read_head!();
        }};
    }

    macro_rules! unpack_bits {
        ($bitCount:expr) => {{
            outputBitMask = 1u32 << (($bitCount) - 1);
            inputBits = 0;
            while outputBitMask != 0 {
                handle_fetch!();
                if (currByte & (inBitMask as u32)) != 0 {
                    inputBits |= outputBitMask;
                }
                outputBitMask >>= 1;
                advance_read_head!();
            }
        }};
    }

    macro_rules! write_byte {
        ($data:expr) => {{
            let byte = ($data) as u8;
            if out_pos >= out.len() {
                out.resize(out_pos + 1, 0);
            }
            out[out_pos] = byte;
            out_pos += 1;
            let index = (dictionaryHead & LZSS_DICTSIZE_MASK) as usize;
            ring_write(index, byte);
            dictionaryHead = (dictionaryHead + 1) & LZSS_DICTSIZE_MASK;
        }};
    }

    loop {
        unpack_bit!();
        if inputBits != 0 {
            unpack_bits!(8);
            write_byte!(inputBits);
        } else {
            unpack_bits!(13);
            let matchOffset = inputBits as i32;
            if matchOffset == 0 {
                break;
            }

            unpack_bits!(4);
            let matchLength = inputBits as i32 + 2;
            let mut i: i32 = 0;
            while i <= matchLength {
                let index =
                    ((matchOffset as u32).wrapping_add(i as u32)) & LZSS_DICTSIZE_MASK;
                let dictionaryValue = ring_read(index as usize);
                write_byte!(dictionaryValue);
                i += 1;
            }
        }
    }

    while inBitMask != 0x80 {
        unpack_bit!();
    }

    Some(out)
}
