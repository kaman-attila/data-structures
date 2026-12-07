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

fn concat(left: *mut Node, right: *mut Node) -> *mut Node {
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
    let char_count = text.chars().count();

    if char_count <= LEAF_CAPACITY {
        return new_leaf(text);
    }

    let mid = text
        .char_indices()
        .nth(char_count / 2)
        .map(|(byte_index, _)| byte_index)
        .unwrap();

    concat(from_str(&text[..mid]), from_str(&text[mid..]))
}

fn insert(rope: *mut Node, mut pos: usize, text: &str) {
    if pos > length(rope) {
        return;
    }

    let text_length = text.chars().count();
    if text_length == 0 {
        return;
    }

    unsafe {
        let mut current = rope;
        while !(*current).left.is_null() {
            if pos < (*current).weight {
                (*current).weight += text_length;
                current = (*current).left;
            } else {
                pos -= (*current).weight;
                current = (*current).right;
            }
        }

        if (*current).size + text_length <= LEAF_CAPACITY {
            for c in (pos..(*current).size).rev() {
                (*current).buffer[c + text_length] = (*current).buffer[c];
            }

            for (n, ch) in text.chars().enumerate() {
                (*current).buffer[pos + n] = ch;
            }

            (*current).size += text_length;
            (*current).weight += text_length;
        } else {
            let buffer = (*current).buffer;

            let before: String = buffer[..pos].iter().collect();
            let after: String = buffer[pos..(*current).size].iter().collect();

            (*current).left = new_leaf(&before);
            (*current).right = concat(from_str(text), new_leaf(&after));
            (*current).weight = pos;
            (*current).size = 0;
        }
    }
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
    let mut text = String::new();

    if !rope.is_null() {
        collect(rope, &mut text);
    }

    text
}

fn collect(node: *mut Node, text: &mut String) {
    unsafe {
        if (*node).left.is_null() {
            let buffer = (*node).buffer;
            let size = (*node).size;
            text.extend(&buffer[..size]);
            return;
        }

        collect((*node).left, text);
        collect((*node).right, text);
    }
}

fn debug(rope: *mut Node) {
    print_node(rope, 0);
    println!();
}

fn print_node(node: *mut Node, depth: usize) {
    let indent = "  ".repeat(depth);

    if node.is_null() {
        println!("{}(empty)", indent);
        return;
    }

    unsafe {
        if (*node).left.is_null() {
            let buffer = (*node).buffer;
            let size = (*node).size;
            let text: String = buffer[..size].iter().collect();
            println!("{}{:?}", indent, text);
        } else {
            println!("{}[{}]", indent, (*node).weight);
            print_node((*node).left, depth + 1);
            print_node((*node).right, depth + 1);
        }
    }
}

fn free_rope(rope: *mut Node) {
    if rope.is_null() {
        return;
    }

    unsafe {
        free_rope((*rope).left);
        free_rope((*rope).right);

        let layout = std::alloc::Layout::new::<Node>();
        std::alloc::dealloc(rope as *mut u8, layout);
    }
}

fn main() {
    let a = concat(new_leaf("I am "), new_leaf("fed "));
    let b = concat(new_leaf("up "), concat(new_leaf("with "), new_leaf("Rust")));
    let rope = concat(a, b);
    debug(rope);

    insert(rope, 5, "not ");
    debug(rope);

    insert(rope, 25, " anymore :-)");
    debug(rope);

    for _ in 0..4 {
        delete_char(rope, 5);
    }
    debug(rope);

    for i in [0, 5, 12, 100] {
        println!("at({}) = {:?}", i, at(rope, i));
    }
    println!("{}", to_string(rope));

    let long = from_str("The quick brown fox jumps over the lazy dog and keeps running");
    debug(long);

    free_rope(rope);
    free_rope(long);
}
