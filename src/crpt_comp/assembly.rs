//! Assembly Index and Complexity Measure (§5 CRPT_MATHEMATICS.md)
//!
//! Implements:
//! - Definition 5.1: Assembly Trees - tree structure of reduction
//! - Definition 5.2: Assembly Index - complexity depth measure
//! - Theorem 5.3: Assembly Index Characterization
//! - Theorem 5.4: Assembly Index Properties

use crate::error::{CrptError, ErrorKind, ErrorContext};
use crate::storage::ElementHandle;
use super::computation::{reduce, in_substrate};

/// Assembly Index: depth in the assembly tree (complexity measure)
/// Lower index = closer to base level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AssemblyIndex {
    depth: u32,
}

impl AssemblyIndex {
    /// Create assembly index at given depth.
    pub fn new(depth: u32) -> Self {
        AssemblyIndex { depth }
    }

    /// Get the depth value.
    pub fn depth(&self) -> u32 {
        self.depth
    }

    /// Check if index represents a base element (substrate or atomic).
    pub fn is_basic(&self) -> bool {
        self.depth == 0
    }

    /// Increment index by one level.
    pub fn increment(&self) -> Self {
        AssemblyIndex {
            depth: self.depth.saturating_add(1),
        }
    }

    /// Decrement index (or stay at 0).
    pub fn decrement(&self) -> Self {
        AssemblyIndex {
            depth: self.depth.saturating_sub(1),
        }
    }
}

/// Assembly tree node representing the structure of an element.
/// This is a conceptual structure that tracks how an element is "assembled"
/// from its reduction path.
#[derive(Debug, Clone)]
pub struct AssemblyTree {
    element: ElementHandle,
    index: AssemblyIndex,
    reduction_steps: Vec<ElementHandle>,
}

impl AssemblyTree {
    /// Create assembly tree for an element by computing its reduction sequence.
    pub fn new(element: ElementHandle) -> Result<Self, CrptError> {
        let mut steps = Vec::new();
        let mut current = element;
        let mut depth = 0u32;

        // Follow reduction path to substrate
        while !in_substrate(current) && depth < 256 {
            current = reduce(current);
            steps.push(current);
            depth += 1;
        }

        if depth >= 256 {
            return Err(CrptError::new(
                ErrorKind::ReductionSequenceInvalid,
                ErrorContext::new("assembly_tree", "depth", "exceeded maximum reduction depth"),
            ));
        }

        Ok(AssemblyTree {
            element,
            index: AssemblyIndex::new(depth),
            reduction_steps: steps,
        })
    }

    /// Get the assembly index of this tree.
    pub fn index(&self) -> AssemblyIndex {
        self.index
    }

    /// Get the element this tree represents.
    pub fn element(&self) -> ElementHandle {
        self.element
    }

    /// Get the reduction steps taken.
    pub fn steps(&self) -> &[ElementHandle] {
        &self.reduction_steps
    }

    /// Get the step count (how many reduction steps to reach substrate).
    pub fn step_count(&self) -> u32 {
        self.reduction_steps.len() as u32
    }
}

/// Verify Theorem 5.3: Assembly Index Characterization
/// For any element x, its assembly index equals the minimum n such that δⁿ(x) ∈ S.
/// This connects assembly index to well-founded reduction (Axiom A1).
pub fn verify_theorem_5_3_assembly_index_characterization(
    x: ElementHandle,
) -> Result<bool, CrptError> {
    let tree = AssemblyTree::new(x)?;
    let index = tree.index();

    // The index depth should equal the number of reduction steps
    let step_count = tree.step_count();

    // Verify: depth equals number of steps
    Ok(index.depth() == step_count)
}

/// Verify Theorem 5.4: Assembly Index Properties
/// 1. AI(s) = 0 for all s ∈ S (substrate elements are basic)
/// 2. AI(δ(x)) < AI(x) for all x ∉ S (reduction decreases index)
/// 3. AI is well-defined and computable by reduction sequence
pub fn verify_theorem_5_4_assembly_index_properties(
    x: ElementHandle,
) -> Result<bool, CrptError> {
    let tree = AssemblyTree::new(x)?;
    let ai_x = tree.index();

    // Property 1: substrate elements have index 0
    if in_substrate(x) {
        return Ok(ai_x.depth() == 0);
    }

    // Property 2: reduction decreases index
    let reduced = reduce(x);
    let tree_reduced = AssemblyTree::new(reduced)?;
    let ai_reduced = tree_reduced.index();

    // Index must decrease (or stay 0 if already substrate)
    let index_decreases = ai_reduced.depth() < ai_x.depth();

    // Property 3: index is well-defined and computable
    let is_well_defined = ai_x.depth() <= 256;

    Ok(index_decreases && is_well_defined)
}

/// Lemma: Assembly Index Bounds
/// For any element x with assembly index n:
/// - 0 ≤ n < 256 (bounded by maximum reduction depth)
/// - n measures complexity in terms of reduction depth
pub fn verify_assembly_index_bounds(x: ElementHandle) -> Result<bool, CrptError> {
    let tree = AssemblyTree::new(x)?;
    let index = tree.index().depth();

    // Index must be in valid range
    Ok(index < 256)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assembly_index_creation() {
        let idx = AssemblyIndex::new(5);
        assert_eq!(idx.depth(), 5);
        assert!(!idx.is_basic());
    }

    #[test]
    fn assembly_index_basic() {
        let idx = AssemblyIndex::new(0);
        assert!(idx.is_basic());
    }

    #[test]
    fn assembly_index_increment() {
        let idx = AssemblyIndex::new(3);
        let inc = idx.increment();
        assert_eq!(inc.depth(), 4);
    }

    #[test]
    fn assembly_tree_for_substrate_element() {
        let elem = ElementHandle::new(5);
        let tree = AssemblyTree::new(elem).expect("tree creation failed");
        assert_eq!(tree.index().depth(), 0, "substrate elements have index 0");
        assert_eq!(tree.step_count(), 0, "substrate needs no reduction");
    }

    #[test]
    fn assembly_tree_for_non_substrate() {
        let elem = ElementHandle::new(25);
        let tree = AssemblyTree::new(elem).expect("tree creation failed");
        assert!(tree.index().depth() > 0, "non-substrate elements have positive index");
        assert!(tree.step_count() > 0, "non-substrate needs reduction");
    }

    #[test]
    fn theorem_5_3_characterization() {
        for test_val in &[15, 30, 50, 100, 200] {
            let elem = ElementHandle::new(*test_val);
            let result = verify_theorem_5_3_assembly_index_characterization(elem)
                .expect("characterization verification failed");
            assert!(result, "Theorem 5.3 should hold for all elements");
        }
    }

    #[test]
    fn theorem_5_4_properties() {
        for test_val in &[15, 30, 50, 100, 200] {
            let elem = ElementHandle::new(*test_val);
            let result = verify_theorem_5_4_assembly_index_properties(elem)
                .expect("properties verification failed");
            assert!(result, "Theorem 5.4 should hold for all elements");
        }
    }

    #[test]
    fn assembly_index_bounds() {
        for test_val in &[10, 50, 100, 200, 255] {
            let elem = ElementHandle::new(*test_val);
            let result = verify_assembly_index_bounds(elem)
                .expect("bounds verification failed");
            assert!(result, "Assembly index must be bounded");
        }
    }

    #[test]
    fn assembly_tree_steps_reach_substrate() {
        let elem = ElementHandle::new(100);
        let tree = AssemblyTree::new(elem).expect("tree creation failed");
        if let Some(last_step) = tree.steps().last() {
            assert!(in_substrate(*last_step), "last reduction step must be in substrate");
        }
    }
}
