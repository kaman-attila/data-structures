const LEAF_CAPACITY: usize = 10;

struct Node {
    weight: usize,
    left: *mut Node,
    right: *mut Node,
    buffer: [char; LEAF_CAPACITY],
    size: usize,
}

fn new_leaf(text: &str) -> *mut Node {
    todo!();
}

fn concat(left: &mut Node, right: &mut Node) -> *mut Node {
    todo!();
}

fn length(rope: &mut Node) -> usize {
    todo!();
}

fn at(rope: &mut Node, i: usize) -> Option<char> {
    todo!();
}

fn from_str(text: &str) -> *mut Node {
    todo!();
}

fn insert(rope: &mut Node, pos: usize, text: &str) {
    todo!();
}

fn delete_char(rope: &mut Node, pos: usize) {
    todo!();
}

fn to_string(rope: &mut Node) -> String {
    todo!();
}

fn debug(rope: &mut Node) {
    todo!();
}

fn free_rope(rope: &mut Node) {
    todo!();
}

fn main() {
    println!("Hello, world!");
}
