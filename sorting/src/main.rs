#[derive(Clone, Copy, Debug)]
struct Item {
    key: u32,
    id: usize,
}

struct Stats {
    comparisons: u64,
    moves: u64,
    max_depth: u32,
}

fn insertion_sort(collection: &mut [Item], stats: &mut Stats) {
    todo!()
}

fn main() {
    println!("Hello, world!");
}
