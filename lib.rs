// lib.rs — Public re-export of both algorithms for Criterion benchmark harness.
// The canonical implementations live in main.rs; this shim exposes the types
// and functions to the benches/ crate without duplication.

/// Public module containing both algorithms and the custom AVL Search Tree.
pub mod distinct_numbers {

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
    ///
    /// Memory allocation is localized within a contiguous `Vec` (the arena)
    /// to avoid heap-allocation overhead of individual node boxes and pointer indirection.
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

    // ── Benchmark Helpers ───────────────────────────────────────────────────────

    /// Generates a pseudo-random sequence stream of size `cardinality` with values seeded deterministically.
    pub fn generate_random_sequence(cardinality: usize, seed: u64) -> Vec<i32> {
        // A simple LCG (Linear Congruential Generator) for deterministic, fast pseudo-random values.
        let mut state = seed;
        (0..cardinality)
            .map(|_| {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                // Map to a reasonable positive range of 1..=1_000_000_000
                let raw_val = (state >> 33) as i64;
                (raw_val.abs() % 1_000_000_000 + 1) as i32
            })
            .collect()
    }
}
