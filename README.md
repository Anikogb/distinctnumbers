# CSES Task 1621 — Distinct Numbers

**Category:** Sorting and Searching  
**Platform:** [CSES Problem Set](https://cses.fi/problemset/task/1621)  
**Language:** Rust (Edition 2024)

---

## Problem Statement

You are given a list of $n$ integers, and your task is to calculate the number of distinct values in the list.

**Constraints:**
- $1 \le n \le 2 \cdot 10^5$
- $1 \le x_i \le 10^9$

**Output:**
Print one integer: the number of distinct values.

---

## Mathematical & Algorithmic Foundation

Let the input sequence stream be represented as a finite multiset $\mathcal{X} = \{x_1, x_2, \ldots, x_n\}$. Our objective is to determine the cardinality of the underlying set $S$:

$$\text{cardinality}(S) = |S| \quad \text{where} \quad S = \{x \mid x \in \mathcal{X}\}$$

### Computational Complexity Bounds
In the comparison-based model of computation, the decision tree model dictates a lower bound of $\Omega(n \log n)$ time complexity to determine the distinct elements. Sorting allows us to cluster duplicate elements contiguously, after which a single linear scan can verify transitions. Alternatively, a balanced binary search tree dynamically maintains a set of unique elements, performing lookups and insertions in $O(\log n)$ time per element, yielding an aggregate complexity of $O(n \log n)$.

---

## Algorithm A — `distinct_cardinality_by_sorting_pipeline`

### Design Philosophy
A **declarative, pipeline-driven functional combinator approach**. The source sequence stream is sorted in-place utilizing an unstable sorting algorithm (minimizing allocation overhead). The count of distinct values is then extracted via a functional iterator pipeline that evaluates adjacent pairs.

### Pipeline Stages
```
sequence_stream (Vec<i32>)
  │
  ├─ .sort_unstable()            // Sort in-place (O(n log n) comparisons)
  │
  ├─ .windows(2)                 // Create overlapping pairs: (x_i, x_{i+1})
  │
  └─ .fold(initial_count, ...)   // Accumulate distinct occurrences
```

**Fold Accumulator Semantics:**
- If the sequence stream is empty, return `0`.
- Otherwise, start with `accumulator = 1`.
- For each overlapping pair `[a, b]`:
  $$\text{accumulator} \leftarrow \text{accumulator} + \begin{cases} 1 & \text{if } a \neq b \\ 0 & \text{if } a = b \end{cases}$$

### Trace Example — $\mathcal{X} = [2, 3, 3, 1, 3]$
1. **Sorted stream**: $[1, 2, 3, 3, 3]$
2. **Overlapping Windows of size 2**:
   - `[1, 2]` $\rightarrow 1 \neq 2 \rightarrow$ accumulator increases to 2.
   - `[2, 3]` $\rightarrow 2 \neq 3 \rightarrow$ accumulator increases to 3.
   - `[3, 3]` $\rightarrow 3 = 3 \rightarrow$ accumulator remains 3.
   - `[3, 3]` $\rightarrow 3 = 3 \rightarrow$ accumulator remains 3.
3. **Result**: `3`. ✓

---

## Algorithm B — `distinct_cardinality_by_balanced_tree_pipeline`

### Design Philosophy
A **purely safe, arena-backed Balanced Binary Search Tree (AVL Tree)**. Rather than performing individual node heap allocations (which introduce severe pointer-indirection overhead and heap fragmentation), we store all nodes in a contiguous arena (`Vec<BinarySearchTreeNode>`). Child relations are represented as optional array indices (`Option<usize>`). 

Balance is enforced at each insertion using left and right rotations to maintain the AVL height invariant:

$$|H_{\text{left}} - H_{\text{right}}| \le 1$$

### Arena Node Layout
```rust
struct BinarySearchTreeNode {
    element_value: i32,
    left_child_index: Option<usize>,
    right_child_index: Option<usize>,
    node_height: i32,
}
```

### Self-Balancing Transitions
Each insertion is processed recursively by traversing down the tree. Upon return, the heights are recalculated and node balances are classified into one of five states:
- `LeftHeavyHard` (balance factor $> 1$): Requires either a Single Right Rotation (Left-Left case) or Double Rotation (Left-Right case).
- `RightHeavyHard` (balance factor $< -1$): Requires either a Single Left Rotation (Right-Right case) or Double Rotation (Right-Left case).
- `LeftHeavySoft` / `RightHeavySoft` / `Equilibrium`: Balanced; height is updated, and the node is returned.

The fold accumulator drives the stream insertion:
```rust
sequence_stream.iter().fold(0, |accumulator, &val| {
    if balanced_tree.insert_element(val) {
        accumulator + 1
    } else {
        accumulator
    }
})
```

---

## Asymptotic Complexity Comparison

| Metric | Algorithm A (Sorting Pipeline) | Algorithm B (Balanced Tree Pipeline) |
|---|---|---|
| **Time Complexity** | $O(n \log n)$ | $O(n \log n)$ |
| **Space Complexity** | $O(n)$ (reuses parsed vector) | $O(n)$ (pre-allocated arena buffer) |
| **Recursion Stack** | $O(1)$ (entirely iterative) | $O(\log n)$ (bounded tree traversal depth) |
| **Heap Allocations** | $1$ allocation (for input vector) | $2$ allocations (input vector + node arena) |
| **Data Locality** | Sequential L1-L2 cache accesses | Strided L3-DRAM cache accesses |
| **Constant Factor** | Extremely low (highly optimized assembly) | Moderate (rotation and node-pointer management) |

---

## Hardware & Memory Analysis

### Memory Layout & Footprint
1. **Algorithm A (Sorting)**:
   - Stores elements in a `Vec<i32>`.
   - Each element is $4$ bytes.
   - For $n = 2 \cdot 10^5$:
     $$\text{Memory} = 2 \cdot 10^5 \times 4 \text{ bytes} \approx 800 \text{ KB}$$
   - This fits entirely within the L2 cache (typically 512 KB to 2 MB per core).

2. **Algorithm B (Balanced Tree)**:
   - Arena contains `BinarySearchTreeNode` entries.
   - Size of `BinarySearchTreeNode` in memory (with 64-bit alignment):
     - `element_value`: $4$ bytes
     - `left_child_index`: $8$ bytes (`Option<usize>` occupies $8$ bytes)
     - `right_child_index`: $8$ bytes (`Option<usize>` occupies $8$ bytes)
     - `node_height`: $4$ bytes
     - Total: $24$ bytes per node.
   - For $n = 2 \cdot 10^5$:
     $$\text{Memory} = 2 \cdot 10^5 \times 24 \text{ bytes} \approx 4.8 \text{ MB}$$
   - This fits comfortably within the L3 cache (typically 8 MB to 64 MB).

### Caching Behavior & Locality
- **Spatial Locality**:
  - **Algorithm A** achieves 100% spatial locality. Iterating through `windows(2)` walks contiguous memory. Since a cache line is 64 bytes, each line holds 16 elements of `i32`. Only 1 cache miss occurs per 16 elements.
  - **Algorithm B** utilizes an arena, which prevents page fragmentation. However, traversing child indices involves jumping to non-adjacent positions in the arena vector, causing cache misses when the tree height exceeds L1/L2 sizes.
- **Temporal Locality**:
  - In Algorithm A, memory is written during sorting and read once sequentially.
  - In Algorithm B, frequently visited ancestors (such as the root node and first few levels) remain pinned in the L1/L2 cache, offering high temporal locality for upper-level comparisons.

---

## Running and Verifying the Solution

### Run All Tests
To run the comprehensive test suite verifying boundaries and equivalence:
```bash
cargo test
```

### Build & Run (CSES Submission Ready)
To build in release mode with full optimizations:
```bash
cargo build --release
```

To run with user inputs:
```bash
echo "5\n2 3 3 1 3" | ./target/release/distinctnumbers
```
**Output:**
```
3
```
