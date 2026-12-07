const ALPHABET: [char; 28] = [
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'l', 'o', 'p', 'q', 'r',
    's', 't', 'u', 'v', 'w', 'x', 'y', 'z', ' ',
];
const ALPHABET_SIZE: usize = ALPHABET.len();

struct TrieNode {
    code: u32,
    children: [*mut TrieNode; ALPHABET_SIZE],
}

fn main() {
    println!("Hello, world!");
}
