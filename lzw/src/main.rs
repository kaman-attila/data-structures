use std::{ops::Index, ptr::null_mut};

const ALPHABET: [char; 28] = [
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'l', 'o', 'p', 'q', 'r',
    's', 't', 'u', 'v', 'w', 'x', 'y', 'z', ' ',
];
const ALPHABET_SIZE: usize = ALPHABET.len();

struct TrieNode {
    code: u32,
    children: [*mut TrieNode; ALPHABET_SIZE],
}

fn new_node(code: u32) -> *mut TrieNode {
    let layout = std::alloc::Layout::new::<TrieNode>();

    unsafe {
        let node = std::alloc::alloc(layout) as *mut TrieNode;
        if node.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        node.write(TrieNode {
            code,
            children: [std::ptr::null_mut(); ALPHABET_SIZE],
        });
        node
    }
}

fn letter_index(c: char) -> Option<usize> {
    for (i, char) in ALPHABET.iter().enumerate() {
        if &c == char {
            return Some(i);
        }
    }

    None
}

fn main() {
    println!("Hello, world!");
}
