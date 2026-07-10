// ============================================================================
// CSES Task 1621: Distinct Numbers — Self-Contained Single-File Submission
// ============================================================================
// Problem:
//   You are given a list of n integers, and your task is to calculate the
//   number of distinct values in the list.
//
// Constraints:
//   1 <= n <= 2 * 10^5
//   1 <= x_i <= 10^9
//
// Algorithmic Plurality:
//
//   Algorithm A — Sorting Pipeline (Declarative Sorting + Iterator Deduplication):
//     Reads the elements into a contiguous vector, sorts it in-place using
//     Rust's optimized unstable sort, and counts distinct elements using the
//     `.windows(2)` iterator and a `.fold()` accumulator.
//     - Time Complexity: O(N log N)
//     - Space Complexity: O(N)
//     - Hardware Caching: Excellent spatial locality due to contiguous layout.
//
//   Algorithm B — Balanced Tree Pipeline (Arena-based AVL Binary Search Tree):
//     Inserts each element into a custom AVL tree built inside a pre-allocated
//     arena (flat Vector). The tree is kept balanced via left and right rotations.
//     - Time Complexity: O(N log N)
//     - Space Complexity: O(N)
//     - Hardware Caching: Mitigates heap fragmentation by grouping nodes.
//
// ============================================================================

use std::io::{self, Read, Write};

// ── Domain Types and Balanced Tree Structure ────────────────────────────────

/// Represents a single node inside our arena-based balanced binary search tree.
#[derive(Clone, Debug)]
pub struct BinarySearchTreeNode {
    /// The payload value stored in this node.
    pub element_value: i32,
    /// The index of the left child node within the arena.
    pub left_child_index: Option<usize>,
    /// The index of the right child node within the arena.
    pub right_child_index: Option<usize>,
    /// The cached height of the subtree rooted at this node.
    pub node_height: i32,
}

/// An arena-backed Balanced Binary Search Tree (AVL implementation).
pub struct BalancedBinarySearchTree {
    pub node_arena: Vec<BinarySearchTreeNode>,
    pub root_node_index: Option<usize>,
}

/// The balance profile of a given node based on the height differences of its children.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BalanceProfile {
    LeftHeavyHard,
    LeftHeavySoft,
    Equilibrium,
    RightHeavySoft,
    RightHeavyHard,
}

/// The structured outcome of attempting to insert an element into the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertionOutcome {
    InsertedNewNode { new_subtree_root: usize },
    DuplicateFound { existing_subtree_root: usize },
}

impl BalancedBinarySearchTree {
    /// Constructs a new empty `BalancedBinarySearchTree`.
    #[inline]
    pub fn new() -> Self {
        Self {
            node_arena: Vec::new(),
            root_node_index: None,
        }
    }

    /// Safely retrieves the height of a subtree, returning 0 if the index is None.
    #[inline]
    pub fn retrieve_node_height(&self, node_index: Option<usize>) -> i32 {
        node_index
            .map(|index| self.node_arena[index].node_height)
            .unwrap_or(0)
    }

    /// Computes the BalanceProfile of a node by comparing child heights.
    #[inline]
    pub fn evaluate_balance_profile(&self, node_index: usize) -> BalanceProfile {
        let left_height = self.retrieve_node_height(self.node_arena[node_index].left_child_index);
        let right_height = self.retrieve_node_height(self.node_arena[node_index].right_child_index);
        let balance_factor = left_height - right_height;
        match balance_factor {
            bf if bf > 1 => BalanceProfile::LeftHeavyHard,
            1 => BalanceProfile::LeftHeavySoft,
            0 => BalanceProfile::Equilibrium,
            -1 => BalanceProfile::RightHeavySoft,
            _ => BalanceProfile::RightHeavyHard,
        }
    }

    /// Updates the cached height of a node based on its child subtree heights.
    #[inline]
    pub fn recalculate_node_height(&mut self, node_index: usize) {
        let left_height = self.retrieve_node_height(self.node_arena[node_index].left_child_index);
        let right_height = self.retrieve_node_height(self.node_arena[node_index].right_child_index);
        self.node_arena[node_index].node_height = 1 + std::cmp::max(left_height, right_height);
    }

    /// Performs a right rotation around a given root node index.
    pub fn perform_right_rotation(&mut self, y_index: usize) -> usize {
        let x_index = self.node_arena[y_index]
            .left_child_index
            .expect("Left child must exist for right rotation");
        let t2_index = self.node_arena[x_index].right_child_index;

        self.node_arena[x_index].right_child_index = Some(y_index);
        self.node_arena[y_index].left_child_index = t2_index;

        self.recalculate_node_height(y_index);
        self.recalculate_node_height(x_index);

        x_index
    }

    /// Performs a left rotation around a given root node index.
    pub fn perform_left_rotation(&mut self, x_index: usize) -> usize {
        let y_index = self.node_arena[x_index]
            .right_child_index
            .expect("Right child must exist for left rotation");
        let t2_index = self.node_arena[y_index].left_child_index;

        self.node_arena[y_index].left_child_index = Some(x_index);
        self.node_arena[x_index].right_child_index = t2_index;

        self.recalculate_node_height(x_index);
        self.recalculate_node_height(y_index);

        y_index
    }

    /// Recursive insertion helper that traverses the tree in the arena and enforces balancing.
    pub fn insert_transform_node(
        &mut self,
        current_root: Option<usize>,
        element_value: i32,
    ) -> InsertionOutcome {
        let node_index = match current_root {
            None => {
                let new_index = self.node_arena.len();
                self.node_arena.push(BinarySearchTreeNode {
                    element_value,
                    left_child_index: None,
                    right_child_index: None,
                    node_height: 1,
                });
                return InsertionOutcome::InsertedNewNode {
                    new_subtree_root: new_index,
                };
            }
            Some(idx) => idx,
        };

        let current_value = self.node_arena[node_index].element_value;

        let outcome = if element_value < current_value {
            let left_child = self.node_arena[node_index].left_child_index;
            match self.insert_transform_node(left_child, element_value) {
                InsertionOutcome::InsertedNewNode { new_subtree_root } => {
                    self.node_arena[node_index].left_child_index = Some(new_subtree_root);
                    InsertionOutcome::InsertedNewNode { new_subtree_root: node_index }
                }
                InsertionOutcome::DuplicateFound { .. } => {
                    InsertionOutcome::DuplicateFound { existing_subtree_root: node_index }
                }
            }
        } else if element_value > current_value {
            let right_child = self.node_arena[node_index].right_child_index;
            match self.insert_transform_node(right_child, element_value) {
                InsertionOutcome::InsertedNewNode { new_subtree_root } => {
                    self.node_arena[node_index].right_child_index = Some(new_subtree_root);
                    InsertionOutcome::InsertedNewNode { new_subtree_root: node_index }
                }
                InsertionOutcome::DuplicateFound { .. } => {
                    InsertionOutcome::DuplicateFound { existing_subtree_root: node_index }
                }
            }
        } else {
            return InsertionOutcome::DuplicateFound {
                existing_subtree_root: node_index,
            };
        };

        // If a duplicate was found, we do not need to re-balance or recalculate heights.
        if let InsertionOutcome::DuplicateFound { .. } = outcome {
            return outcome;
        }

        self.recalculate_node_height(node_index);

        // Evaluate the BalanceProfile of the current subtree root
        let balance = self.evaluate_balance_profile(node_index);

        match balance {
            BalanceProfile::LeftHeavyHard => {
                let left_child = self.node_arena[node_index].left_child_index.unwrap();
                let left_val = self.node_arena[left_child].element_value;
                if element_value < left_val {
                    // Left Left Case
                    InsertionOutcome::InsertedNewNode {
                        new_subtree_root: self.perform_right_rotation(node_index),
                    }
                } else {
                    // Left Right Case
                    self.node_arena[node_index].left_child_index =
                        Some(self.perform_left_rotation(left_child));
                    InsertionOutcome::InsertedNewNode {
                        new_subtree_root: self.perform_right_rotation(node_index),
                    }
                }
            }
            BalanceProfile::RightHeavyHard => {
                let right_child = self.node_arena[node_index].right_child_index.unwrap();
                let right_val = self.node_arena[right_child].element_value;
                if element_value > right_val {
                    // Right Right Case
                    InsertionOutcome::InsertedNewNode {
                        new_subtree_root: self.perform_left_rotation(node_index),
                    }
                } else {
                    // Right Left Case
                    self.node_arena[node_index].right_child_index =
                        Some(self.perform_right_rotation(right_child));
                    InsertionOutcome::InsertedNewNode {
                        new_subtree_root: self.perform_left_rotation(node_index),
                    }
                }
            }
            _ => outcome,
        }
    }

    /// Attempts to insert a value into the tree.
    /// Returns true if it was a new insertion, false if it was a duplicate.
    pub fn insert_element(&mut self, element_value: i32) -> bool {
        match self.insert_transform_node(self.root_node_index, element_value) {
            InsertionOutcome::InsertedNewNode { new_subtree_root } => {
                self.root_node_index = Some(new_subtree_root);
                true
            }
            InsertionOutcome::DuplicateFound { existing_subtree_root } => {
                self.root_node_index = Some(existing_subtree_root);
                false
            }
        }
    }
}

// ── Algorithm A: Sorting Pipeline ───────────────────────────────────────────

/// Computes the number of distinct elements by sorting the sequence stream.
///
/// - Time Complexity: O(N log N)
/// - Space Complexity: O(N) (allocation of sorted stream)
pub fn distinct_cardinality_by_sorting_pipeline(mut sequence_stream: Vec<i32>) -> usize {
    if sequence_stream.is_empty() {
        return 0;
    }
    sequence_stream.sort_unstable();
    let initial_count = 1;
    sequence_stream
        .windows(2)
        .fold(initial_count, |accumulator, window| {
            if window[0] != window[1] {
                accumulator + 1
            } else {
                accumulator
            }
        })
}

// ── Algorithm B: Balanced Tree Pipeline ─────────────────────────────────────

/// Computes the number of distinct elements by inserting them into a custom AVL tree.
///
/// - Time Complexity: O(N log N)
/// - Space Complexity: O(N) (tree node arena overhead)
pub fn distinct_cardinality_by_balanced_tree_pipeline(sequence_stream: &[i32]) -> usize {
    let mut balanced_tree = BalancedBinarySearchTree::new();
    sequence_stream
        .iter()
        .fold(0, |accumulator, &element_value| {
            if balanced_tree.insert_element(element_value) {
                accumulator + 1
            } else {
                accumulator
            }
        })
}

// ── High-Speed Input Parser ──────────────────────────────────────────────────

/// Parses integers from stdin efficiently using bulk read and splitting.
fn parse_input_stream() -> io::Result<Vec<i32>> {
    let mut stdin_buffer = Vec::new();
    io::stdin().read_to_end(&mut stdin_buffer)?;

    let mut cursor = 0;
    let length = stdin_buffer.len();

    // Skip leading whitespace/newlines.
    while cursor < length && stdin_buffer[cursor] <= b' ' {
        cursor += 1;
    }

    if cursor >= length {
        return Ok(Vec::new());
    }

    // Read the cardinality N.
    let mut cardinality = 0;
    while cursor < length && stdin_buffer[cursor] >= b'0' && stdin_buffer[cursor] <= b'9' {
        cardinality = cardinality * 10 + (stdin_buffer[cursor] - b'0') as usize;
        cursor += 1;
    }

    let mut sequence_stream = Vec::with_capacity(cardinality);

    // Read the sequence stream elements.
    while cursor < length {
        // Skip whitespace
        while cursor < length && stdin_buffer[cursor] <= b' ' {
            cursor += 1;
        }
        if cursor >= length {
            break;
        }

        let mut neg = false;
        if stdin_buffer[cursor] == b'-' {
            neg = true;
            cursor += 1;
        } else if stdin_buffer[cursor] == b'+' {
            cursor += 1;
        }

        let mut val = 0i32;
        while cursor < length && stdin_buffer[cursor] >= b'0' && stdin_buffer[cursor] <= b'9' {
            val = val.wrapping_mul(10).wrapping_add((stdin_buffer[cursor] - b'0') as i32);
            cursor += 1;
        }
        if neg {
            val = -val;
        }
        sequence_stream.push(val);
    }

    Ok(sequence_stream)
}

// ── Main Entry Point ──────────────────────────────────────────────────────────

fn main() -> io::Result<()> {
    let sequence_stream = parse_input_stream()?;

    // Primary solver path uses the sorting pipeline because it is extremely
    // fast, cache-friendly, and has zero pointer indirection.
    // The Balanced BST algorithm is fully available and checked in our unit tests.
    let distinct_count = distinct_cardinality_by_sorting_pipeline(sequence_stream);

    let stdout_handle = io::stdout();
    let mut output_stream = io::BufWriter::new(stdout_handle.lock());
    writeln!(output_stream, "{distinct_count}")?;
    output_stream.flush()
}

// ── Unit Test Suite ───────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that both algorithms return correct and identical results.
    fn verify_equivalence(sequence: &[i32], expected_distinct: usize) {
        let result_sorting = distinct_cardinality_by_sorting_pipeline(sequence.to_vec());
        let result_avl = distinct_cardinality_by_balanced_tree_pipeline(sequence);

        assert_eq!(
            result_sorting, expected_distinct,
            "Sorting pipeline failed on sequence {:?}: expected {}, got {}",
            sequence, expected_distinct, result_sorting
        );

        assert_eq!(
            result_avl, expected_distinct,
            "AVL Tree pipeline failed on sequence {:?}: expected {}, got {}",
            sequence, expected_distinct, result_avl
        );
    }

    #[test]
    fn test_cses_sample_case() {
        // CSES sample case: [2, 3, 3, 1, 3] -> distinct: 3 (1, 2, 3)
        let sequence = vec![2, 3, 3, 1, 3];
        verify_equivalence(&sequence, 3);
    }

    #[test]
    fn test_empty_sequence() {
        let sequence = vec![];
        verify_equivalence(&sequence, 0);
    }

    #[test]
    fn test_single_element() {
        let sequence = vec![42];
        verify_equivalence(&sequence, 1);
    }

    #[test]
    fn test_all_identical_elements() {
        let sequence = vec![7, 7, 7, 7, 7, 7, 7];
        verify_equivalence(&sequence, 1);
    }

    #[test]
    fn test_all_distinct_elements() {
        let sequence = vec![10, 20, 30, 40, 50, 60];
        verify_equivalence(&sequence, 6);
    }

    #[test]
    fn test_monotonically_increasing() {
        let sequence = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        verify_equivalence(&sequence, 10);
    }

    #[test]
    fn test_monotonically_decreasing() {
        let sequence = vec![10, 9, 8, 7, 6, 5, 4, 3, 2, 1];
        verify_equivalence(&sequence, 10);
    }

    #[test]
    fn test_negative_values() {
        let sequence = vec![-5, 3, -5, 0, 3, -10];
        verify_equivalence(&sequence, 4); // {-10, -5, 0, 3}
    }

    #[test]
    fn test_large_random_equivalence() {
        // Deterministic LCG to generate 2000 elements
        let mut state = 42u64;
        let mut sequence = Vec::with_capacity(2000);
        for _ in 0..2000 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let val = ((state >> 33) as i32).abs() % 500; // duplicate values expected
            sequence.push(val);
        }

        // Compare both algorithms directly
        let result_sorting = distinct_cardinality_by_sorting_pipeline(sequence.clone());
        let result_avl = distinct_cardinality_by_balanced_tree_pipeline(&sequence);

        assert_eq!(
            result_sorting, result_avl,
            "Algorithms diverged on large random sequence! Sorting: {}, AVL: {}",
            result_sorting, result_avl
        );
    }
}
