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

fn merge_sort(collection: &mut [Item], stats: &mut Stats) {
    let mut buffer = collection.to_vec();
    merge_sort_recursive(collection, &mut buffer, stats, 1);
}

fn merge_sort_recursive(
    collection: &mut [Item],
    buffer: &mut [Item],
    stats: &mut Stats,
    depth: u32,
) {
    let collection_length = collection.len();

    if collection_length < 2 {
        return;
    }

    stats.max_depth = stats.max_depth.max(depth);

    let mid = collection_length / 2;

    merge_sort_recursive(&mut collection[..mid], &mut buffer[..mid], stats, depth + 1);
    merge_sort_recursive(&mut collection[mid..], &mut buffer[mid..], stats, depth + 1);
    merge(collection, buffer, stats, mid)
}

fn merge(collection: &mut [Item], buffer: &mut [Item], stats: &mut Stats, mid: usize) {
    let collection_length = collection.len();
    buffer.copy_from_slice(collection);

    let mut i = 0;
    let mut j = mid;
    let mut k = 0;

    while i < mid && j < collection_length {
        stats.comparisons += 1;
        if buffer[i].key <= buffer[j].key {
            collection[k] = buffer[i];
            i += 1;
        } else {
            collection[k] = buffer[j];
            j += 1;
        }
        stats.moves += 1;
        k += 1;
    }

    while i < mid {
        collection[k] = buffer[i];
        stats.moves += 1;
        i += 1;
        k += 1;
    }

    while j < collection_length {
        collection[k] = buffer[j];
        stats.moves += 1;
        j += 1;
        k += 1;
    }
}

fn main() {
    println!("Hello, world!");
}
