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
    let collection_length = collection.len();

    if collection_length < 2 {
        return;
    }

    for i in 1..collection_length {
        let current_item = collection[i];
        let mut j = i;
        while j > 0 {
            stats.comparisons += 1;
            if collection[j - 1].key <= current_item.key {
                break;
            }

            collection[j] = collection[j - 1];
            stats.moves += 1;
            j -= 1;
        }
        collection[j] = current_item;
        stats.moves += 1;
    }
}

fn main() {
    println!("Hello, world!");
}
