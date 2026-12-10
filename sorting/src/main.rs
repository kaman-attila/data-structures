use std::vec;

#[derive(Clone, Copy, Debug)]
struct Item {
    key: u32,
    id: usize,
}

#[derive(Clone)]
struct Stats {
    comparisons: u64,
    moves: u64,
    max_depth: u32,
}

#[derive(Clone, Copy)]
enum Pivot {
    First,
    Middle,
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

fn quick_sort(collection: &mut [Item], stats: &mut Stats, pivot: Pivot) {
    quick_sort_recursive(collection, stats, pivot, 1);
}

fn quick_sort_recursive(collection: &mut [Item], stats: &mut Stats, pivot: Pivot, depth: u32) {
    if collection.len() < 2 {
        return;
    }

    stats.max_depth = stats.max_depth.max(depth);

    let p = partition(collection, stats, pivot);

    quick_sort_recursive(&mut collection[..p], stats, pivot, depth + 1);
    quick_sort_recursive(&mut collection[p + 1..], stats, pivot, depth + 1);
}

fn partition(collection: &mut [Item], stats: &mut Stats, pivot: Pivot) -> usize {
    let last = collection.len() - 1;

    let chosen_pivot = match pivot {
        Pivot::First => 0,
        Pivot::Middle => last / 2,
    };

    collection.swap(chosen_pivot, last);
    stats.moves += 2;
    let pivot_key = collection[last].key;

    let mut i: usize = 0;
    for j in 0..last {
        stats.comparisons += 1;
        if collection[j].key < pivot_key {
            collection.swap(i, j);
            stats.moves += 2;
            i += 1;
        }
    }

    collection.swap(i, last);
    stats.moves += 2;

    i
}

fn heap_sort(collection: &mut [Item], stats: &mut Stats) {
    if collection.len() < 2 {
        return;
    }

    heapify(collection, stats);

    for end in (1..collection.len()).rev() {
        collection.swap(0, end);
        stats.moves += 2;
        sift_down(&mut collection[..end], 0, stats);
    }
}

fn heapify(collection: &mut [Item], stats: &mut Stats) {
    let mid = collection.len() / 2;
    for i in (0..mid).rev() {
        sift_down(collection, i, stats);
    }
}

fn sift_down(heap: &mut [Item], mut index: usize, stats: &mut Stats) {
    let heap_size = heap.len();

    loop {
        let left_child = 2 * index + 1;
        let right_child = 2 * index + 2;
        let mut largest = index;

        if left_child < heap_size {
            stats.comparisons += 1;
            if heap[left_child].key > heap[largest].key {
                largest = left_child;
            }
        }

        if right_child < heap_size {
            stats.comparisons += 1;
            if heap[right_child].key > heap[largest].key {
                largest = right_child;
            }
        }

        if largest == index {
            return;
        }

        heap.swap(index, largest);
        stats.moves += 2;
        index = largest;
    }
}

fn counting_sort(collection: &mut [Item], stats: &mut Stats, max_key: u32) {
    counting_sort_by(collection, stats, max_key as usize, |item| {
        item.key as usize
    });
}

fn counting_sort_by(
    collection: &mut [Item],
    stats: &mut Stats,
    max_key: usize,
    key: impl Fn(&Item) -> usize,
) {
    let collection_length = collection.len();

    if collection_length < 2 {
        return;
    }

    let mut starts = vec![0; max_key as usize + 1];
    for item in collection.iter() {
        starts[key(item)] += 1;
    }

    let mut total = 0;
    for i in 0..starts.len() {
        let count = starts[i];
        starts[i] = total;
        total += count;
    }

    let mut output = collection.to_vec();
    for item in collection.iter() {
        let position = key(item);
        output[position] = *item;
        starts[item.key as usize] += 1;
    }

    for i in 0..collection_length {
        collection[i] = output[i];
        stats.moves += 1;
    }
}

fn radix_sort(collection: &mut [Item], stats: &mut Stats) {
    let mut largest = 0;
    for item in collection.iter() {
        if item.key > largest {
            largest = item.key;
        }
    }

    let mut exp = 1;
    while largest / exp >= 1 {
        counting_sort_by(collection, stats, 9, |item| {
            ((item.key / exp) % 10) as usize
        });
        exp *= 10;
    }
}

fn main() {
    let cases: Vec<(&str, Vec<u32>)> = vec![
        ("duplicates", vec![5, 3, 8, 3, 1, 5, 2, 5, 6, 1]),
        ("sorted", (0..1000).collect()),
        ("reversed", (0..1000).rev().collect()),
    ];

    let sortings = [
        "insertion",
        "merge",
        "quick (first)",
        "quick (middle)",
        "heap",
        "counting",
        "radix",
    ];

    for (case_name, keys) in cases.iter() {
        let input: Vec<Item> = keys
            .iter()
            .enumerate()
            .map(|(id, &key)| Item { key, id })
            .collect();
        let max_key = *keys.iter().max().unwrap();

        println!("=== {} ({} items) ===", case_name, input.len());

        for sorting in sortings {
            let mut collection = input.clone();
            let mut stats = Stats {
                comparisons: 0,
                moves: 0,
                max_depth: 0,
            };

            match sorting {
                "insertion" => insertion_sort(&mut collection, &mut stats),
                "merge" => merge_sort(&mut collection, &mut stats),
                "quick (first)" => quick_sort(&mut collection, &mut stats, Pivot::First),
                "quick (middle)" => quick_sort(&mut collection, &mut stats, Pivot::Middle),
                "heap" => heap_sort(&mut collection, &mut stats),
                "counting" => counting_sort(&mut collection, &mut stats, max_key),
                "radix" => radix_sort(&mut collection, &mut stats),
                _ => {}
            }

            let first: Vec<String> = collection
                .iter()
                .take(10)
                .map(|item| format!("{}({})", item.key, item.id))
                .collect();

            println!(
                "{:<15} comparisons: {:>7}, moves: {:>7}, depth: {:>4} | {}",
                sorting,
                stats.comparisons,
                stats.moves,
                stats.max_depth,
                first.join(" ")
            );
        }
        println!();
    }
}
