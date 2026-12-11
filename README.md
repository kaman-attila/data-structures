# Data Structures in Rust

Different data structures and algorithms implemented from scratch in Rust, organized as a Cargo workspace.

## Project Structure

* `gap_buffer`: Gap buffer text editor data structure
* `tailed_linked_list`: Singly linked list with head and tail pointers using manual memory management
* `mesh`: 3D triangle mesh processing and spatial distance queries
* `graph`: Mesh adjacency list and Breadth-First Search (BFS) traversal
* `dictionary`: Dictionary with Binary Search Tree and a root pointer using manual memory management
* `weighted_graph`: Shortest path finder in weighted graphs using Dijkstra, Topological order (with DFS) and Bellman-Ford algorithms
* `ring_buffer`: Ring buffer queue data structure
* `spanning_tree`: Minimum spanning tree finder for weighted undirected graphs using Kruskal (with Union-Find) and Prim algorithms
* `rope`: Rope text editor data structure built on a weighted binary tree
* `lzw`: LZW text compression and decompression using a trie with manual memory management
* `sorting`: Comparison of insertion, merge, quick, heap, counting and radix sort on different inputs
* `priority_queue`: Generic binary heap priority queue

## Usage

Each workspace member is a standalone binary crate and can be run from the root directory using the `-p` (package) flag:

```bash
cargo run -p [workspace_member]
```
