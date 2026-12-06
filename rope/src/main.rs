const LEAF_CAPACITY: usize = 10;

struct Node {
    weight: usize,
    left: *mut Node,
    right: *mut Node,
    buffer: [char; LEAF_CAPACITY],
    size: usize,
}

fn main() {
    println!("Hello, world!");
}
