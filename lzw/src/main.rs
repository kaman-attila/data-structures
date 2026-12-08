const ALPHABET: [char; 27] = [
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's',
    't', 'u', 'v', 'w', 'x', 'y', 'z', ' ',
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

fn decode(codes: &[u32]) -> String {
    let mut table: Vec<(u32, char)> = vec![(0, '\0')];
    for &c in ALPHABET.iter() {
        table.push((0, c));
    }

    let mut output = "".to_string();
    let mut previous: Option<u32> = None;

    for &code in codes {
        let current: String = if (code as usize) < table.len() {
            string_of(&table, code)
        } else if code as usize == table.len() {
            let p = previous.expect("First code cannot be unknown");
            let prev_string = string_of(&table, p);
            let first = prev_string.chars().next().unwrap();
            format!("{}{}", prev_string, first)
        } else {
            panic!("Invalid code: {}", code);
        };

        if let Some(p) = previous {
            let first = current.chars().next().unwrap();
            table.push((p, first));
        }

        output.push_str(&current);
        previous = Some(code);
    }

    output
}

fn string_of(table: &Vec<(u32, char)>, mut code: u32) -> String {
    let mut letters = Vec::new();
    while code != 0 {
        let (parent, c) = table[code as usize];
        letters.push(c);
        code = parent;
    }
    letters.iter().rev().collect()
}

fn debug(root: *mut TrieNode) {
    print_trie(root, String::new(), 0);
    println!();
}

fn print_trie(node: *mut TrieNode, word: String, depth: usize) {
    if node.is_null() {
        return;
    }

    unsafe {
        println!("{}{:?} : {}", "  ".repeat(depth), word, (*node).code);

        for i in 0..ALPHABET_SIZE {
            let child = (*node).children[i];
            if !child.is_null() {
                let mut child_word = word.clone();
                child_word.push(ALPHABET[i]);
                print_trie(child, child_word, depth + 1);
            }
        }
    }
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
    println!("letter_index('a') = {:?}", letter_index('a'));
    println!("letter_index('z') = {:?}", letter_index('z'));
    println!("letter_index(' ') = {:?}", letter_index(' '));
    println!("letter_index('A') = {:?}", letter_index('A'));
    println!();

    let node = new_node(42);
    unsafe {
        println!("new_node(42).code = {}", (*node).code);
    }
    println!("count_nodes(single node) = {}", count_nodes(node));
    free_trie(node);
    println!();

    let (root, next_code) = init_trie();
    debug(root);
    println!("next free code = {}", next_code);
    println!("count_nodes(init_trie) = {}", count_nodes(root));
    free_trie(root);
    println!();

    let table: Vec<(u32, char)> = vec![(0, '\0'), (0, 'a'), (0, 'b'), (1, 'b'), (3, 'b')];
    println!("string_of(0) = {:?}", string_of(&table, 0));
    println!("string_of(1) = {:?}", string_of(&table, 1));
    println!("string_of(3) = {:?}", string_of(&table, 3));
    println!("string_of(4) = {:?}", string_of(&table, 4));
    println!();

    let codes = encode("abbabbabab");
    println!("encode(\"abbabbabab\") = {:?}", codes);
    println!("decode = {:?}", decode(&codes));
    println!();

    let codes = encode("aaaaaaa");
    println!("encode(\"aaaaaaa\") = {:?}", codes);
    println!("decode = {:?}", decode(&codes));
    println!();

    let codes = encode("");
    println!("encode(\"\") = {:?}", codes);
    println!("decode = {:?}", decode(&codes));
    println!();

    let codes = encode("a");
    println!("encode(\"a\") = {:?}", codes);
    println!("decode = {:?}", decode(&codes));
    println!();

    let text = "to be or not to be";
    let codes = encode(text);
    println!("encode({:?}) = {:?}", text, codes);
    println!("decode = {:?}", decode(&codes));
    println!("{} chars -> {} codes", text.chars().count(), codes.len());
    println!();
}
