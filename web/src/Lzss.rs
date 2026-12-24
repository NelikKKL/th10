// Port of Lzss.hpp + Lzss.cpp.
// LZSS compressor and binary tree maintenance.

use crate::Decompress::{ring_read, ring_write};

#[derive(Clone, Copy, Default)]
pub struct LzssTreeNode {
    pub parent: i32,
    pub left: i32,
    pub right: i32,
}

pub static mut g_LzssTree: [LzssTreeNode; 0x2001] = [LzssTreeNode {
    parent: 0,
    left: 0,
    right: 0,
}; 0x2001];

const LZSS_OFFSET_BITS: u32 = 13;
const LZSS_LENGTH_BITS: u32 = 4;
const LZSS_DICTSIZE: usize = 1usize << LZSS_OFFSET_BITS;
const LZSS_BREAKEVEN: u32 = 3;
const LZSS_LOOKAHEAD_MAX: u32 = (1u32 << LZSS_LENGTH_BITS) + LZSS_BREAKEVEN - 1;
const LZSS_DICTSIZE_MASK: u32 = (LZSS_DICTSIZE as u32) - 1;

#[inline]
fn dictpos_mod(pos: u32, amount: u32) -> u32 {
    pos.wrapping_add(amount) & LZSS_DICTSIZE_MASK
}

fn tree_get(index: usize) -> LzssTreeNode {
    unsafe { g_LzssTree[index] }
}

fn tree_set(index: usize, value: LzssTreeNode) {
    unsafe {
        g_LzssTree[index] = value;
    }
}

pub fn InitTree(root: i32) {
    let root_index = root as usize;
    let mut dict_node = tree_get(LZSS_DICTSIZE);
    dict_node.right = root;
    tree_set(LZSS_DICTSIZE, dict_node);

    let mut root_node = tree_get(root_index);
    root_node.parent = LZSS_DICTSIZE as i32;
    root_node.right = 0;
    root_node.left = 0;
    tree_set(root_index, root_node);
}

pub fn InitEncoderState() {
    let mut i: usize = 0;
    while i < LZSS_DICTSIZE {
        ring_write(i, 0);
        i += 1;
    }

    i = 0;
    while i < LZSS_DICTSIZE + 1 {
        tree_set(
            i,
            LzssTreeNode {
                parent: 0,
                left: 0,
                right: 0,
            },
        );
        i += 1;
    }
}

pub fn AddString(newNode: i32, matchPosition: &mut i32) -> i32 {
    if newNode == 0 {
        return 0;
    }

    let mut testNode = tree_get(LZSS_DICTSIZE).right;
    let mut matchLength: i32 = 0;
    loop {
        let mut i: i32 = 0;
        let mut delta: i32 = 0;
        while i < LZSS_LOOKAHEAD_MAX as i32 {
            let a = ring_read(dictpos_mod(newNode as u32, i as u32) as usize) as i32;
            let b = ring_read(dictpos_mod(testNode as u32, i as u32) as usize) as i32;
            delta = a - b;
            if delta != 0 {
                break;
            }
            i += 1;
        }

        if i >= matchLength {
            matchLength = i;
            *matchPosition = testNode;
            if matchLength >= LZSS_LOOKAHEAD_MAX as i32 {
                ReplaceNode(testNode, newNode);
                return matchLength;
            }
        }

        let is_right = delta >= 0;
        let child = if is_right {
            tree_get(testNode as usize).right
        } else {
            tree_get(testNode as usize).left
        };

        if child == 0 {
            let mut test_node = tree_get(testNode as usize);
            if is_right {
                test_node.right = newNode;
            } else {
                test_node.left = newNode;
            }
            tree_set(testNode as usize, test_node);

            let mut new_node = tree_get(newNode as usize);
            new_node.parent = testNode;
            new_node.right = 0;
            new_node.left = 0;
            tree_set(newNode as usize, new_node);
            return matchLength;
        }
        testNode = child;
    }
}

pub fn DeleteString(node: i32) {
    let node_index = node as usize;
    let node_data = tree_get(node_index);
    if node_data.parent == 0 {
        return;
    }

    if node_data.right == 0 {
        ContractNode(node, node_data.left);
    } else if node_data.left == 0 {
        ContractNode(node, node_data.right);
    } else {
        let replacement = FindNextNode(node);
        DeleteString(replacement);
        ReplaceNode(node, replacement);
    }
}

pub fn ContractNode(oldNode: i32, newNode: i32) {
    let old_data = tree_get(oldNode as usize);
    let parent = old_data.parent;

    let mut new_data = tree_get(newNode as usize);
    new_data.parent = parent;
    tree_set(newNode as usize, new_data);

    let mut parent_data = tree_get(parent as usize);
    if parent_data.right == oldNode {
        parent_data.right = newNode;
    } else {
        parent_data.left = newNode;
    }
    tree_set(parent as usize, parent_data);

    let mut old_cleared = tree_get(oldNode as usize);
    old_cleared.parent = 0;
    tree_set(oldNode as usize, old_cleared);
}

pub fn ReplaceNode(oldNode: i32, newNode: i32) {
    let old_data = tree_get(oldNode as usize);
    let parent = old_data.parent;

    let mut parent_data = tree_get(parent as usize);
    if parent_data.left == oldNode {
        parent_data.left = newNode;
    } else {
        parent_data.right = newNode;
    }
    tree_set(parent as usize, parent_data);

    tree_set(newNode as usize, old_data);

    let new_data = tree_get(newNode as usize);
    let left_index = new_data.left as usize;
    let right_index = new_data.right as usize;

    let mut left_data = tree_get(left_index);
    left_data.parent = newNode;
    tree_set(left_index, left_data);

    let mut right_data = tree_get(right_index);
    right_data.parent = newNode;
    tree_set(right_index, right_data);

    let mut old_cleared = tree_get(oldNode as usize);
    old_cleared.parent = 0;
    tree_set(oldNode as usize, old_cleared);
}

pub fn FindNextNode(node: i32) -> i32 {
    let mut next = tree_get(node as usize).left;
    while tree_get(next as usize).right != 0 {
        next = tree_get(next as usize).right;
    }
    next
}

pub fn CompressData(input: &[u8], inputSize: i32, outputSize: &mut i32) -> Option<Vec<u8>> {
    let input_size = inputSize.max(0) as usize;

    let mut outputBitMask: u8 = 0x80;
    let mut outputBits: u32 = 0;
    let mut output: Vec<u8> = vec![0u8; (input_size * 2).max(16)];
    let mut output_pos: usize = 0;
    let mut input_pos: usize = 0;

    macro_rules! advance {
        () => {{
            outputBitMask >>= 1;
            if outputBitMask == 0 {
                if output_pos >= output.len() {
                    output.resize(output_pos + 1, 0);
                }
                output[output_pos] = outputBits as u8;
                output_pos += 1;
                outputBits = 0;
                outputBitMask = 0x80;
            }
        }};
    }

    macro_rules! pack_bit {
        ($bit:expr) => {{
            if $bit {
                outputBits |= outputBitMask as u32;
            }
            advance!();
        }};
    }

    *outputSize = 0;
    InitEncoderState();

    let mut dictionaryHead: u32 = 1;
    let mut i: i32 = 0;
    let mut dictionaryValue: i32;
    while i < LZSS_LOOKAHEAD_MAX as i32 {
        if input_pos >= input_size {
            dictionaryValue = -1;
        } else {
            dictionaryValue = input[input_pos] as i32;
            input_pos += 1;
        }
        if dictionaryValue == -1 {
            break;
        }
        ring_write(
            dictionaryHead as usize + i as usize,
            dictionaryValue as u8,
        );
        i += 1;
    }

    let mut maxMatchLength: i32 = i;
    InitTree(dictionaryHead as i32);
    let mut matchLength: i32 = 0;
    let mut matchOffset: i32 = 0;

    while maxMatchLength > 0 {
        if matchLength > maxMatchLength {
            matchLength = maxMatchLength;
        }

        let bytesToCopyToDictionary: i32;
        if matchLength <= 2 {
            bytesToCopyToDictionary = 1;
            pack_bit!(true);

            let mut bitfieldMask: u32 = 1u32 << 7;
            let ring_byte = ring_read(dictionaryHead as usize) as u32;
            while bitfieldMask != 0 {
                if (bitfieldMask & ring_byte) != 0 {
                    outputBits |= outputBitMask as u32;
                }
                advance!();
                bitfieldMask >>= 1;
            }
        } else {
            bytesToCopyToDictionary = matchLength;
            pack_bit!(false);

            let mut bitfieldMask: u32 = 1u32 << (LZSS_OFFSET_BITS - 1);
            while bitfieldMask != 0 {
                if (bitfieldMask & matchOffset as u32) != 0 {
                    outputBits |= outputBitMask as u32;
                }
                advance!();
                bitfieldMask >>= 1;
            }

            let mut bitfieldMask: u32 = 1u32 << (LZSS_LENGTH_BITS - 1);
            let length_bits = (matchLength - LZSS_BREAKEVEN as i32) as u32;
            while bitfieldMask != 0 {
                if (bitfieldMask & length_bits) != 0 {
                    outputBits |= outputBitMask as u32;
                }
                advance!();
                bitfieldMask >>= 1;
            }
        }

        let mut copy_i: i32 = 0;
        while copy_i < bytesToCopyToDictionary {
            DeleteString(dictpos_mod(dictionaryHead, LZSS_LOOKAHEAD_MAX) as i32);

            if input_pos >= input_size {
                dictionaryValue = -1;
            } else {
                dictionaryValue = input[input_pos] as i32;
                input_pos += 1;
            }

            if dictionaryValue == -1 {
                maxMatchLength -= 1;
            } else {
                ring_write(
                    dictpos_mod(dictionaryHead, LZSS_LOOKAHEAD_MAX) as usize,
                    dictionaryValue as u8,
                );
            }

            dictionaryHead = dictpos_mod(dictionaryHead, 1);
            if maxMatchLength != 0 {
                matchLength = AddString(dictionaryHead as i32, &mut matchOffset);
            }
            copy_i += 1;
        }
    }

    pack_bit!(false);
    let mut bitfieldMask: u32 = 1u32 << (LZSS_OFFSET_BITS - 1);
    while bitfieldMask != 0 {
        advance!();
        bitfieldMask >>= 1;
    }

    *outputSize = output_pos as i32;
    output.truncate(output_pos);
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Decompress::DecompressData;

    #[test]
    fn lzss_roundtrip() {
        let input =
            b"Hello TH10 web port! Hello TH10 web port! Hello TH10 web port! 0123456789";
        let mut out_size: i32 = 0;
        let compressed = CompressData(input, input.len() as i32, &mut out_size)
            .expect("CompressData returned None");
        assert!(out_size > 0);
        let decompressed = DecompressData(
            &compressed[..out_size as usize],
            out_size,
            None,
            input.len() as i32,
        )
        .expect("DecompressData returned None");
        assert_eq!(&decompressed[..input.len()], &input[..]);
    }
}
