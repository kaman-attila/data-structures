const LEAF_CAPACITY: usize = 10;

struct Node {
    weight: usize,
    left: *mut Node,
    right: *mut Node,
    buffer: [char; LEAF_CAPACITY],
    size: usize,
}

fn new_leaf(text: &str) -> *mut Node {
    let char_count = text.chars().count();
    if char_count > LEAF_CAPACITY {
        panic!(
            "leaf text '{}' is longer than {} chars",
            text, LEAF_CAPACITY
        );
    }

    let mut buffer = ['\0'; LEAF_CAPACITY];
    for (i, c) in text.chars().enumerate() {
        buffer[i] = c;
    }

    let layout = std::alloc::Layout::new::<Node>();
    unsafe {
        let node = std::alloc::alloc(layout) as *mut Node;
        if node.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        node.write(Node {
            weight: char_count,
            left: std::ptr::null_mut(),
            right: std::ptr::null_mut(),
            buffer,
            size: char_count,
        });
        node
    }
}

fn concat(left: &mut Node, right: &mut Node) -> *mut Node {
    let layout = std::alloc::Layout::new::<Node>();
    unsafe {
        let node: *mut Node = std::alloc::alloc(layout) as *mut Node;
        if node.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        (*node).weight = length(left);
        (*node).left = left;
        (*node).right = right;
        (*node).buffer = ['\0'; LEAF_CAPACITY];
        (*node).size = 0;
        node
    }
}

fn length(rope: *mut Node) -> usize {
    if rope.is_null() {
        return 0;
    }

    let mut length = 0;

    unsafe {
        let mut current = rope;
        while !(*current).right.is_null() {
            length += (*current).weight;
            current = (*current).right;
        }
        length += (*current).weight;
    }

    length
}

fn at(rope: *mut Node, mut i: usize) -> Option<char> {
    if i >= length(rope) {
        return None;
    }

    unsafe {
        let mut current = rope;
        while !(*current).left.is_null() {
            if i < (*current).weight {
                current = (*current).left;
            } else {
                i -= (*current).weight;
                current = (*current).right;
            }
        }
        Some((*current).buffer[i])
    }
}

fn from_str(text: &str) -> *mut Node {
    todo!();
}

fn insert(rope: *mut Node, pos: usize, text: &str) {
    todo!();
}

fn delete_char(rope: *mut Node, mut pos: usize) {
    if pos >= length(rope) {
        return;
    }

    unsafe {
        let mut current = rope;
        while !(*current).left.is_null() {
            if pos < (*current).weight {
                (*current).weight -= 1;
                current = (*current).left;
            } else {
                pos -= (*current).weight;
                current = (*current).right;
            }
        }

        for c in pos..((*current).size - 1) {
            (*current).buffer[c] = (*current).buffer[c + 1];
        }
        (*current).size -= 1;
        (*current).weight -= 1;
    }
}

fn to_string(rope: *mut Node) -> String {
    todo!();
}

fn debug(rope: *mut Node) {
    todo!();
}

fn free_rope(rope: *mut Node) {
    todo!();
}

fn main() {
    println!("Hello, world!");
}
