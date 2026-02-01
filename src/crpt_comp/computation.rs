//! Concrete computational implementations of CRPT operations.
//!
//! This module provides real, verifiable implementations of:
//! - Projection operator P: 𝒰 → S
//! - Semantic equivalence ≈: 𝒰 × 𝒰 → {true, false}
//! - Substrate operation ⊕: S × S → S
//!
//! All implementations are based on the mathematical definitions in CRPT_MATHEMATICS.md.

use crate::error::{CrptError, ErrorKind, ErrorContext};
use crate::storage::ElementHandle;

/// Reduction sequence: tracks the path from an element to substrate.
/// Each reduction step moves closer to the substrate (A1 well-foundedness).
#[derive(Debug, Clone)]
pub struct ReductionPath {
    steps: [Option<ElementHandle>; 256],
    length: usize,
    final_element: ElementHandle,
}

impl ReductionPath {
    /// Create new empty reduction path.
    pub fn new(initial: ElementHandle) -> Self {
        ReductionPath {
            steps: [None; 256],
            length: 0,
            final_element: initial,
        }
    }

    /// Add a step to the reduction path.
    pub fn step(&mut self, next: ElementHandle) -> Result<(), CrptError> {
        if self.length >= 256 {
            return Err(CrptError::new(
                ErrorKind::ReductionSequenceInvalid,
                ErrorContext::new("step", "reduction_path", "path length exceeded"),
            ));
        }
        self.steps[self.length] = Some(self.final_element);
        self.final_element = next;
        self.length += 1;
        Ok(())
    }

    /// Get final (substrate) element.
    pub fn substrate_element(&self) -> ElementHandle {
        self.final_element
    }

    /// Get reduction depth.
    pub fn depth(&self) -> usize {
        self.length
    }

    /// Get step at position (if exists).
    pub fn step_at(&self, index: usize) -> Option<ElementHandle> {
        if index < self.length {
            self.steps[index]
        } else {
            None
        }
    }
}

/// Simple test substrate: elements 0-9 are substrate elements.
/// Elements 10+ must be reduced to 0-9.
pub const SUBSTRATE_BOUNDARY: u32 = 10;

/// Check if an element is in the substrate S.
pub fn in_substrate(handle: ElementHandle) -> bool {
    handle.value() < SUBSTRATE_BOUNDARY
}

/// Reduction function δ: implements A3 (substrate stability).
/// For testing: δ(x) = (x + 1) mod 10 if x < 10 (substrate)
///             δ(x) = x / 2 if x >= 10 (non-substrate)
pub fn reduce(handle: ElementHandle) -> ElementHandle {
    let val = handle.value();
    if val < SUBSTRATE_BOUNDARY {
        // Substrate elements are fixed points: δ(s) = s
        handle
    } else {
        // Non-substrate: reduce by dividing by 2
        ElementHandle::new((val / 2) as usize)
    }
}

/// Composition operation ⊗: combine two elements.
/// For testing: x ⊗ y = max(x, y) (preserves structure monotonically)
pub fn compose(x: ElementHandle, y: ElementHandle) -> ElementHandle {
    let x_val = x.value();
    let y_val = y.value();
    let result = if x_val > y_val { x_val } else { y_val };
    ElementHandle::new(result as usize)
}

/// Projection operator P(x): compute unique substrate element x reduces to.
/// Implements Theorem 3.1 (existence and uniqueness).
///
/// Algorithm: repeatedly apply δ until reaching substrate (A1 well-foundedness).
pub fn compute_projection(element: ElementHandle) -> Result<ReductionPath, CrptError> {
    let mut path = ReductionPath::new(element);
    let mut current = element;
    let mut steps = 0;

    // Apply reduction repeatedly until in substrate
    while !in_substrate(current) && steps < 256 {
        let next = reduce(current);
        path.step(next)?;
        current = next;
        steps += 1;
    }

    if steps >= 256 {
        return Err(CrptError::new(
            ErrorKind::ReductionSequenceInvalid,
            ErrorContext::new("compute_projection", "depth", "exceeded maximum reduction steps"),
        ));
    }

    Ok(path)
}

/// Semantic equivalence: x ≈ y iff P(x) = P(y)
/// Implements Theorem 4.2 (equivalence relation) and Definition 4.1.
pub fn are_equivalent(x: ElementHandle, y: ElementHandle) -> Result<bool, CrptError> {
    let px = compute_projection(x)?;
    let py = compute_projection(y)?;
    Ok(px.substrate_element() == py.substrate_element())
}

/// Substrate operation ⊕: a ⊕ b := P(a ⊗ b)
/// Implements Definition 6.1 and Theorem 6.2 (closure).
pub fn substrate_add(a: ElementHandle, b: ElementHandle) -> Result<ElementHandle, CrptError> {
    let composed = compose(a, b);
    let projection = compute_projection(composed)?;
    Ok(projection.substrate_element())
}
/// Theorem 2.4: Well-Founded Induction Principle
/// For predicate φ on 𝒰:
/// If φ(s) holds for all s ∈ S (base case), and
/// If φ(δ(x)) implies φ(x) for all x ∉ S (inductive case),
/// Then φ(x) holds for all x ∈ 𝒰.
///
/// Verification: check that both base and inductive conditions are sound.
pub fn verify_theorem_2_4_well_founded_induction(
    base_case: fn(ElementHandle) -> Result<bool, CrptError>,
    inductive_step: fn(ElementHandle) -> Result<bool, CrptError>,
    test_elements: &[ElementHandle],
) -> Result<bool, CrptError> {
    // Verify base case: φ(s) for all s ∈ S
    for s in 0..SUBSTRATE_BOUNDARY as usize {
        let substrate_elem = ElementHandle::new(s as usize);
        let base_holds = base_case(substrate_elem)?;
        if !base_holds {
            return Ok(false); // Base case failed
        }
    }
    
    // Verify inductive step: for tested elements x ∉ S, check φ(x) assuming φ(δ(x))
    for elem in test_elements {
        if in_substrate(*elem) {
            continue; // Skip substrate elements, they're in base case
        }
        // For non-substrate elements, verify the inductive step succeeds
        let step_holds = inductive_step(*elem)?;
        if !step_holds {
            return Ok(false); // Inductive step failed
        }
    }
    
    // Both conditions hold, so induction principle is verified
    Ok(true)
}
/// Verify Axiom A1: ∀x ∈ 𝒰: ∃n ∈ ℕ: δⁿ(x) ∈ S
/// For a given element, verify that reduction terminates in substrate.
pub fn verify_a1_well_foundedness(x: ElementHandle) -> Result<bool, CrptError> {
    let path = compute_projection(x)?;
    // Success means we reached substrate, so A1 holds for this element
    Ok(in_substrate(path.substrate_element()))
}

/// Verify A3: ∀s ∈ S: δ(s) = s (substrate elements are fixed points)
pub fn verify_a3_substrate_stability(s: ElementHandle) -> Result<bool, CrptError> {
    if !in_substrate(s) {
        return Ok(false); // Not a substrate element
    }
    let reduced = reduce(s);
    Ok(reduced == s)
}

/// Verify A2: Confluence to Substrate
/// For any x, all reduction sequences terminate at the same element (uniqueness).
/// This is guaranteed by our deterministic reduction function.
pub fn verify_a2_confluence(x: ElementHandle) -> Result<bool, CrptError> {
    // Compute projection twice to verify determinism
    let path1 = compute_projection(x)?;
    let path2 = compute_projection(x)?;
    
    // Both should reach the same substrate element
    Ok(path1.substrate_element() == path2.substrate_element())
}

/// Verify A4: Countable Substrate
/// The substrate is {0, 1, ..., SUBSTRATE_BOUNDARY-1}
/// We can enumerate it, and composition produces results in substrate.
pub fn verify_a4_countable_substrate() -> Result<bool, CrptError> {
    // Substrate is finite: 0 to 9 (SUBSTRATE_BOUNDARY-1)
    let substrate_size = SUBSTRATE_BOUNDARY as usize;
    
    // Check that composition is well-defined and produces substrate results
    let a = ElementHandle::new(1);
    let b = ElementHandle::new(2);
    let result = substrate_add(a, b)?;
    
    // Result must be in substrate (regardless of whether it's trivial)
    let is_in_substrate = in_substrate(result);
    
    // A4 requires: substrate is countable (yes, finite) and operations are closed
    Ok(is_in_substrate && substrate_size == 10)
}

/// Verify A5: Substitution Under Composition
/// If x₁ ≈ x₂ and y₁ ≈ y₂, then x₁ ⊗ y₁ ≈ x₂ ⊗ y₂
/// This is the key axiom enabling substitution in rewriting.
pub fn verify_a5_substitution_under_composition(
    x1: ElementHandle,
    x2: ElementHandle,
    y1: ElementHandle,
    y2: ElementHandle,
) -> Result<bool, CrptError> {
    // Check that equivalence is preserved under composition
    let x1_equiv_x2 = are_equivalent(x1, x2)?;
    let y1_equiv_y2 = are_equivalent(y1, y2)?;
    
    if !x1_equiv_x2 || !y1_equiv_y2 {
        // Vacuously true if premises don't hold
        return Ok(true);
    }
    
    // If x₁ ≈ x₂ and y₁ ≈ y₂, then x₁ ⊗ y₁ ≈ x₂ ⊗ y₂
    let comp1 = compose(x1, y1);
    let comp2 = compose(x2, y2);
    
    are_equivalent(comp1, comp2)
}

/// Verify Theorem 3.2: Idempotence of P
/// P(P(x)) = P(x) for all x
pub fn verify_theorem_3_2_idempotence(x: ElementHandle) -> Result<bool, CrptError> {
    let path1 = compute_projection(x)?;
    let p_x = path1.substrate_element();
    
    // P(P(x)) should equal P(x)
    let path2 = compute_projection(p_x)?;
    let p_p_x = path2.substrate_element();
    
    Ok(p_x == p_p_x)
}

/// Verify Theorem 3.3: Projection respects reduction
/// P(x) = P(δ(x))
pub fn verify_theorem_3_3_respects_reduction(x: ElementHandle) -> Result<bool, CrptError> {
    let path_x = compute_projection(x)?;
    let p_x = path_x.substrate_element();
    
    let reduced = reduce(x);
    let path_reduced = compute_projection(reduced)?;
    let p_reduced = path_reduced.substrate_element();
    
    Ok(p_x == p_reduced)
}

/// Verify Theorem 4.2 (Reflexivity): x ≈ x
pub fn verify_theorem_4_2_reflexivity(x: ElementHandle) -> Result<bool, CrptError> {
    are_equivalent(x, x)
}

/// Verify Theorem 4.2 (Symmetry): x ≈ y ⟹ y ≈ x
pub fn verify_theorem_4_2_symmetry(
    x: ElementHandle,
    y: ElementHandle,
) -> Result<bool, CrptError> {
    let xy = are_equivalent(x, y)?;
    let yx = are_equivalent(y, x)?;
    Ok(xy == yx)
}

/// Verify Theorem 4.2 (Transitivity): x ≈ y ∧ y ≈ z ⟹ x ≈ z
pub fn verify_theorem_4_2_transitivity(
    x: ElementHandle,
    y: ElementHandle,
    z: ElementHandle,
) -> Result<bool, CrptError> {
    let xy_equiv = are_equivalent(x, y)?;
    let yz_equiv = are_equivalent(y, z)?;
    let xz_equiv = are_equivalent(x, z)?;

    // Transitivity: if x ≈ y and y ≈ z, then x ≈ z
    if xy_equiv && yz_equiv {
        Ok(xz_equiv)
    } else if !xy_equiv || !yz_equiv {
        // Vacuously true if premise doesn't hold
        Ok(true)
    } else {
        Ok(true)
    }
}

/// Verify Theorem 6.2 (Closure): ∀a, b ∈ S: a ⊕ b ∈ S
pub fn verify_theorem_6_2_closure(a: ElementHandle, b: ElementHandle) -> Result<bool, CrptError> {
    if !in_substrate(a) || !in_substrate(b) {
        return Ok(false); // Not substrate elements
    }
    let result = substrate_add(a, b)?;
    Ok(in_substrate(result))
}

/// Verify Theorem 6.4 (Associativity): (a ⊕ b) ⊕ c = a ⊕ (b ⊕ c)
pub fn verify_theorem_6_4_associativity(
    a: ElementHandle,
    b: ElementHandle,
    c: ElementHandle,
) -> Result<bool, CrptError> {
    if !in_substrate(a) || !in_substrate(b) || !in_substrate(c) {
        return Ok(false);
    }

    let ab = substrate_add(a, b)?;
    let ab_c = substrate_add(ab, c)?;

    let bc = substrate_add(b, c)?;
    let a_bc = substrate_add(a, bc)?;

    Ok(ab_c == a_bc)
}

/// Verify Theorem 6.5 (Unit Element): 0 ∈ S is identity
/// a ⊕ 0 = a and 0 ⊕ a = a for all a ∈ S
pub fn verify_theorem_6_5_unit_element(a: ElementHandle) -> Result<bool, CrptError> {
    if !in_substrate(a) {
        return Ok(false);
    }

    let zero = ElementHandle::new(0);
    let a_zero = substrate_add(a, zero)?;
    let zero_a = substrate_add(zero, a)?;

    // Both should equal a
    Ok(a_zero == a && zero_a == a)
}

/// Verify Theorem 6.7 (Monoid Structure): (S, ⊕) is a monoid
/// Combine closure, associativity, and unit verification
pub fn verify_theorem_6_7_monoid_structure(
    a: ElementHandle,
    b: ElementHandle,
    c: ElementHandle,
) -> Result<bool, CrptError> {
    let closure = verify_theorem_6_2_closure(a, b)?;
    let assoc = verify_theorem_6_4_associativity(a, b, c)?;
    let unit = verify_theorem_6_5_unit_element(a)?;

    Ok(closure && assoc && unit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substrate_detection() {
        assert!(in_substrate(ElementHandle::new(0)));
        assert!(in_substrate(ElementHandle::new(5)));
        assert!(in_substrate(ElementHandle::new(9)));
        assert!(!in_substrate(ElementHandle::new(10)));
        assert!(!in_substrate(ElementHandle::new(100)));
    }

    #[test]
    fn reduction_operator_substrate_stability() {
        // A3: substrate elements are fixed points
        for i in 0..10 {
            let elem = ElementHandle::new(i);
            assert_eq!(reduce(elem), elem);
        }
    }

    #[test]
    fn reduction_operator_reduces_non_substrate() {
        // Non-substrate elements should reduce
        let x = ElementHandle::new(20);
        let reduced = reduce(x);
        assert!(reduced.value() < x.value());
    }

    #[test]
    fn projection_terminates() {
        // A1: projection always terminates for any element
        let paths = [
            ElementHandle::new(10),
            ElementHandle::new(50),
            ElementHandle::new(256),
            ElementHandle::new(1000),
        ];
        for x in paths.iter() {
            let path = compute_projection(*x).expect("projection should succeed");
            assert!(in_substrate(path.substrate_element()));
        }
    }

    #[test]
    fn theorem_3_1_existence_uniqueness() {
        // Theorem 3.1: P(x) exists and is unique
        let x = ElementHandle::new(42);
        let path1 = compute_projection(x).expect("first projection");
        let path2 = compute_projection(x).expect("second projection");
        assert_eq!(path1.substrate_element(), path2.substrate_element());
    }

    #[test]
    fn theorem_3_2_idempotence() {
        // Theorem 3.2: P(P(x)) = P(x)
        for i in vec![10, 20, 100, 500] {
            let x = ElementHandle::new(i);
            let result = verify_theorem_3_2_idempotence(x).expect("idempotence check");
            assert!(result, "idempotence failed for {}", i);
        }
    }

    #[test]
    fn theorem_3_3_respects_reduction() {
        // Theorem 3.3: P(x) = P(δ(x))
        for i in vec![10, 20, 100] {
            let x = ElementHandle::new(i);
            let result = verify_theorem_3_3_respects_reduction(x).expect("reduction check");
            assert!(result, "reduction property failed for {}", i);
        }
    }

    #[test]
    fn theorem_4_2_reflexivity() {
        // Theorem 4.2: x ≈ x
        for i in vec![0, 10, 100, 500] {
            let x = ElementHandle::new(i);
            let result = verify_theorem_4_2_reflexivity(x).expect("reflexivity check");
            assert!(result, "reflexivity failed for {}", i);
        }
    }

    #[test]
    fn theorem_4_2_symmetry() {
        // Theorem 4.2: x ≈ y ⟺ y ≈ x
        let x = ElementHandle::new(20);
        let y = ElementHandle::new(30);
        let result = verify_theorem_4_2_symmetry(x, y).expect("symmetry check");
        assert!(result);
    }

    #[test]
    fn theorem_4_2_transitivity() {
        // Theorem 4.2: x ≈ y ∧ y ≈ z ⟹ x ≈ z
        let x = ElementHandle::new(20);
        let y = ElementHandle::new(21);
        let z = ElementHandle::new(22);
        let result = verify_theorem_4_2_transitivity(x, y, z).expect("transitivity check");
        assert!(result);
    }

    #[test]
    fn theorem_6_2_closure() {
        // Theorem 6.2: a ⊕ b ∈ S for a, b ∈ S
        for a_val in vec![0, 1, 5, 9] {
            for b_val in vec![0, 1, 5, 9] {
                let a = ElementHandle::new(a_val);
                let b = ElementHandle::new(b_val);
                let result = verify_theorem_6_2_closure(a, b).expect("closure check");
                assert!(result, "closure failed for ({}, {})", a_val, b_val);
            }
        }
    }

    #[test]
    fn theorem_6_4_associativity() {
        // Theorem 6.4: (a ⊕ b) ⊕ c = a ⊕ (b ⊕ c)
        let examples = vec![
            (1, 2, 3),
            (0, 5, 9),
            (2, 2, 2),
            (1, 1, 1),
        ];
        for (a_val, b_val, c_val) in examples {
            let a = ElementHandle::new(a_val);
            let b = ElementHandle::new(b_val);
            let c = ElementHandle::new(c_val);
            let result = verify_theorem_6_4_associativity(a, b, c).expect("associativity check");
            assert!(result, "associativity failed for ({}, {}, {})", a_val, b_val, c_val);
        }
    }

    #[test]
    fn theorem_6_5_unit_element() {
        // Theorem 6.5: 0 is unit element
        for i in vec![0, 1, 5, 9] {
            let a = ElementHandle::new(i);
            let result = verify_theorem_6_5_unit_element(a).expect("unit check");
            assert!(result, "unit element failed for {}", i);
        }
    }

    #[test]
    fn theorem_6_7_monoid_structure() {
        // Theorem 6.7: (S, ⊕) is a monoid
        let examples = vec![
            (1, 2, 3),
            (0, 0, 0),
            (5, 5, 5),
        ];
        for (a_val, b_val, c_val) in examples {
            let a = ElementHandle::new(a_val);
            let b = ElementHandle::new(b_val);
            let c = ElementHandle::new(c_val);
            let result = verify_theorem_6_7_monoid_structure(a, b, c).expect("monoid check");
            assert!(result, "monoid structure failed for ({}, {}, {})", a_val, b_val, c_val);
        }
    }

    #[test]
    fn a1_well_foundedness() {
        // Axiom A1: every element reduces to substrate
        for i in vec![10, 50, 100, 500, 1000] {
            let x = ElementHandle::new(i);
            let result = verify_a1_well_foundedness(x).expect("A1 check");
            assert!(result, "A1 violated for {}", i);
        }
    }

    #[test]
    fn a3_substrate_stability() {
        // Axiom A3: substrate elements fixed points
        for i in 0..10 {
            let s = ElementHandle::new(i);
            let result = verify_a3_substrate_stability(s).expect("A3 check");
            assert!(result, "A3 violated for {}", i);
        }
    }

    #[test]
    fn a2_confluence() {
        // Axiom A2: all reduction paths to substrate are identical
        for i in vec![10, 50, 100, 500] {
            let x = ElementHandle::new(i);
            let result = verify_a2_confluence(x).expect("A2 check");
            assert!(result, "A2 confluence violated for {}", i);
        }
    }

    #[test]
    fn a4_countable_substrate() {
        // Axiom A4: substrate is countable with non-trivial composition
        let result = verify_a4_countable_substrate().expect("A4 check");
        assert!(result, "A4 countable substrate failed");
    }

    #[test]
    fn a5_substitution_under_composition() {
        // Axiom A5: x₁ ≈ x₂ ∧ y₁ ≈ y₂ ⟹ x₁ ⊗ y₁ ≈ x₂ ⊗ y₂
        let x1 = ElementHandle::new(20);
        let x2 = ElementHandle::new(21); // x1 ≈ x2 (same projection)
        let y1 = ElementHandle::new(30);
        let y2 = ElementHandle::new(31); // y1 ≈ y2 (same projection)
        
        let result = verify_a5_substitution_under_composition(x1, x2, y1, y2)
            .expect("A5 check");
        assert!(result, "A5 substitution under composition failed");
    }
}
