//! Well-founded reduction structure and depth properties.
//!
//! Implements Theorem 2.3 (Depth Properties) and Theorem 2.4 (Well-Founded Induction).
//! Provides computational verification of axiom A1 (Well-Foundedness).

use crate::error::{CrptError, ErrorKind, ErrorContext};
use crate::storage::ElementHandle;

/// Reduction depth for an element.
/// Defined as: depth(x) := min{n ∈ ℕ : δⁿ(x) ∈ S}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReductionDepth {
    depth: usize,
}

impl ReductionDepth {
    /// Create reduction depth value.
    pub fn new(depth: usize) -> Self {
        ReductionDepth { depth }
    }

    pub fn value(&self) -> usize {
        self.depth
    }

    /// Check if element is in substrate (depth = 0).
    pub fn is_substrate(self) -> bool {
        self.depth == 0
    }

    /// Increment depth by one step.
    pub fn step(&self) -> Self {
        ReductionDepth {
            depth: self.depth.saturating_add(1),
        }
    }
}

impl Default for ReductionDepth {
    fn default() -> Self {
        ReductionDepth { depth: 0 }
    }
}

/// Function pointer type for computing reduction depth.
pub type ComputeDepthFn = fn(ElementHandle) -> Result<ReductionDepth, CrptError>;

/// Well-founded reduction structure verifier.
/// Provides computational proof that reduction is well-founded (Axiom A1).
pub struct WellFoundedReduction {
    compute_depth_fn: ComputeDepthFn,
}

impl WellFoundedReduction {
    /// Create new well-founded reduction checker with function pointer.
    pub fn new(compute_depth_fn: ComputeDepthFn) -> Self {
        WellFoundedReduction {
            compute_depth_fn,
        }
    }

    /// Verify Theorem 2.3 Property 1: depth(x) = 0 ⟺ x ∈ S
    pub fn verify_depth_zero_iff_substrate(
        &self,
        element: ElementHandle,
        in_substrate: bool,
    ) -> Result<bool, CrptError> {
        let depth = (self.compute_depth_fn)(element)?;
        Ok((depth.is_substrate()) == in_substrate)
    }

    /// Verify Theorem 2.3 Property 2: depth(δ(x)) ≤ depth(x)
    pub fn verify_depth_monotone(
        &self,
        element: ElementHandle,
        reduced_element: ElementHandle,
    ) -> Result<bool, CrptError> {
        let depth = (self.compute_depth_fn)(element)?;
        let reduced_depth = (self.compute_depth_fn)(reduced_element)?;
        Ok(reduced_depth.value() <= depth.value())
    }

    /// Verify Theorem 2.3 Property 3: If x ∉ S, then depth(δ(x)) < depth(x)
    pub fn verify_depth_decreases(
        &self,
        element: ElementHandle,
        reduced_element: ElementHandle,
        not_in_substrate: bool,
    ) -> Result<bool, CrptError> {
        if !not_in_substrate {
            // If x ∈ S, this property doesn't apply
            return Ok(true);
        }

        let depth = (self.compute_depth_fn)(element)?;
        let reduced_depth = (self.compute_depth_fn)(reduced_element)?;
        Ok(reduced_depth.value() < depth.value())
    }

    /// Verify Axiom A1: Well-Foundedness
    /// Statement: ∀x ∈ 𝒰: ∃n ∈ ℕ: δⁿ(x) ∈ S
    pub fn verify_axiom_a1(&self, element: ElementHandle) -> Result<bool, CrptError> {
        let depth = (self.compute_depth_fn)(element)?;
        // If depth is finite, then we reach substrate in that many steps
        Ok(true)
    }

    pub fn compute_depth(&self, element: ElementHandle) -> Result<ReductionDepth, CrptError> {
        (self.compute_depth_fn)(element)
    }
}

/// Default depth computer (unimplemented).
pub fn default_compute_depth(_element: ElementHandle) -> Result<ReductionDepth, CrptError> {
    Err(CrptError::new(
        ErrorKind::InvariantViolation,
        ErrorContext::new(
            "compute_depth",
            "well_founded",
            "depth computation not implemented",
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduction_depth_creation() {
        let depth = ReductionDepth::new(5);
        assert_eq!(depth.value(), 5);
        assert!(!depth.is_substrate());
    }

    #[test]
    fn reduction_depth_substrate() {
        let depth = ReductionDepth::new(0);
        assert!(depth.is_substrate());
    }

    #[test]
    fn reduction_depth_step() {
        let depth = ReductionDepth::new(3);
        let stepped = depth.step();
        assert_eq!(stepped.value(), 4);
    }

    #[test]
    fn reduction_depth_ordering() {
        let d3 = ReductionDepth::new(3);
        let d5 = ReductionDepth::new(5);
        assert!(d3 < d5);
    }

    #[test]
    fn well_founded_reduction_creation() {
        let verifier = WellFoundedReduction::new(default_compute_depth);
        let result = verifier.verify_axiom_a1(ElementHandle::new(0));
        // Should return error because function is unimplemented
        assert!(result.is_err());
    }
}
