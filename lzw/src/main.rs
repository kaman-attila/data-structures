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

fn init_trie() -> (*mut TrieNode, u32) {
    let root = new_node(0);
    let mut code = 1;

    unsafe {
        for i in 0..ALPHABET_SIZE {
            (*root).children[i] = new_node(code);
            code += 1;
        }
    }

    (root, code)
}

fn encode(text: &str) -> Vec<u32> {
    let (root, mut next_code) = init_trie();
    let mut codes = Vec::new();
    let mut current = root;

    for c in text.chars() {
        let index = match letter_index(c) {
            Some(i) => i,
            None => panic!("The character: {} is not in the alphabet.", c),
        };

        unsafe {
            let child = (*current).children[index];

            if !child.is_null() {
                current = child;
            } else {
                codes.push((*current).code);
                (*current).children[index] = new_node(next_code);
                next_code += 1;
                current = (*root).children[index];
            }
        }
    }

    if current != root {
        unsafe {
            codes.push((*current).code);
        }
    }

    debug(root);
    free_trie(root);
    codes
}

fn count_nodes(root: *mut TrieNode) -> usize {
    let mut node_count = 1;

    unsafe {
        for child in (*root).children {
            if child != std::ptr::null_mut() {
                node_count += 1;
                count_nodes(child);
            }
        }
    }

    node_count
}

fn debug(root: *mut TrieNode) {
    todo!()
}

fn free_trie(root: *mut TrieNode) {
    if root.is_null() {
        return;
    }

    unsafe {
        for child in (*root).children {
            free_trie(child);
        }

        let layout = std::alloc::Layout::new::<TrieNode>();
        std::alloc::dealloc(root as *mut u8, layout);
    }
}

fn main() {
    println!("Hello, world!");
}
