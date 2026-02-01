//! Axiom definitions and checkers for Compositional Projection.
//!
//! A1: Well-Foundedness - ∀x ∈ 𝒰: ∃n ∈ ℕ: δⁿ(x) ∈ S
//! A2: Confluence to Substrate - ∀x, s₁, s₂ ∈ S: (x →* s₁ ∧ x →* s₂) ⟹ s₁ = s₂
//! A3: Substrate Stability - ∀s ∈ S: δ(s) = s
//! A4: Countable Substrate - |S| = ℵ₀ ∧ ∃a, b ∈ S: a ⊗ b ∉ {a, b}
//! A5: Substitution Under Composition - If x →* s ⟺ y →* s, then x ⊗ z →* s' ⟺ y ⊗ z →* s'

use crate::error::{CrptError, ErrorKind, ErrorContext};
use crate::storage::ElementHandle;
use super::computation::{
    verify_a1_well_foundedness, verify_a2_confluence, verify_a3_substrate_stability,
    verify_a4_countable_substrate, verify_a5_substitution_under_composition,
};

/// Enumeration of the five axioms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axiom {
    A1WellFoundedness,
    A2ConfluenceToSubstrate,
    A3SubstrateStability,
    A4CountableSubstrate,
    A5SubstitutionUnderComposition,
}

impl Axiom {
    pub fn description(&self) -> &'static str {
        match self {
            Axiom::A1WellFoundedness => "Well-Foundedness: every element reaches substrate",
            Axiom::A2ConfluenceToSubstrate => "Confluence to Substrate: reduction to substrate is unique",
            Axiom::A3SubstrateStability => "Substrate Stability: substrate elements are fixed points",
            Axiom::A4CountableSubstrate => "Countable Substrate: substrate is countably infinite",
            Axiom::A5SubstitutionUnderComposition => "Substitution Under Composition: composition respects equivalence",
        }
    }
}

/// Axiom checker using function pointers.
pub type CheckAxiomFn = fn() -> Result<bool, CrptError>;

/// Axiom verification structure.
pub struct AxiomChecker {
    check_a1: CheckAxiomFn,
    check_a2: CheckAxiomFn,
    check_a3: CheckAxiomFn,
    check_a4: CheckAxiomFn,
    check_a5: CheckAxiomFn,
}

impl AxiomChecker {
    /// Create new axiom checker with function pointer handlers.
    pub fn new(
        check_a1: CheckAxiomFn,
        check_a2: CheckAxiomFn,
        check_a3: CheckAxiomFn,
        check_a4: CheckAxiomFn,
        check_a5: CheckAxiomFn,
    ) -> Self {
        AxiomChecker {
            check_a1,
            check_a2,
            check_a3,
            check_a4,
            check_a5,
        }
    }

    /// Check axiom A1: Well-Foundedness.
    pub fn check_a1(&self) -> Result<bool, CrptError> {
        (self.check_a1)()
    }

    /// Check axiom A2: Confluence to Substrate.
    pub fn check_a2(&self) -> Result<bool, CrptError> {
        (self.check_a2)()
    }

    /// Check axiom A3: Substrate Stability.
    pub fn check_a3(&self) -> Result<bool, CrptError> {
        (self.check_a3)()
    }

    /// Check axiom A4: Countable Substrate.
    pub fn check_a4(&self) -> Result<bool, CrptError> {
        (self.check_a4)()
    }

    /// Check axiom A5: Substitution Under Composition.
    pub fn check_a5(&self) -> Result<bool, CrptError> {
        (self.check_a5)()
    }

    /// Check all five axioms.
    pub fn check_all(&self) -> Result<bool, CrptError> {
        let a1 = self.check_a1()?;
        let a2 = self.check_a2()?;
        let a3 = self.check_a3()?;
        let a4 = self.check_a4()?;
        let a5 = self.check_a5()?;

        Ok(a1 && a2 && a3 && a4 && a5)
    }
}

/// Default axiom checker: verifies all five axioms using real implementations.
/// A1: Tests well-foundedness on representative elements
/// A2: Tests confluence via deterministic reduction
/// A3: Tests substrate stability on all substrate elements
/// A4: Tests countability and non-trivial composition
/// A5: Tests substitution property
pub fn default_axiom_check_a1() -> Result<bool, CrptError> {
    // Test well-foundedness on representative elements
    for i in 0..20 {
        let h = ElementHandle::new(i);
        if !verify_a1_well_foundedness(h)? {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn default_axiom_check_a2() -> Result<bool, CrptError> {
    // Test confluence on representative elements
    for i in 0..20 {
        let h = ElementHandle::new(i);
        if !verify_a2_confluence(h)? {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn default_axiom_check_a3() -> Result<bool, CrptError> {
    // Test substrate stability on all substrate elements (0-9)
    for s in 0..10 {
        let h = ElementHandle::new(s);
        if !verify_a3_substrate_stability(h)? {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn default_axiom_check_a4() -> Result<bool, CrptError> {
    // Test countable substrate property
    verify_a4_countable_substrate()
}

pub fn default_axiom_check_a5() -> Result<bool, CrptError> {
    // Test substitution under composition
    let x1 = ElementHandle::new(5);
    let x2 = ElementHandle::new(5);
    let y1 = ElementHandle::new(3);
    let y2 = ElementHandle::new(3);
    verify_a5_substitution_under_composition(x1, x2, y1, y2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axiom_descriptions() {
        assert!(Axiom::A1WellFoundedness.description().contains("Well-Foundedness"));
        assert!(Axiom::A2ConfluenceToSubstrate.description().contains("Confluence"));
        assert!(Axiom::A3SubstrateStability.description().contains("Stability"));
        assert!(Axiom::A4CountableSubstrate.description().contains("Countable"));
        assert!(Axiom::A5SubstitutionUnderComposition.description().contains("Substitution"));
    }

    #[test]
    fn axiom_checker_creation() {
        let checker = AxiomChecker::new(
            default_axiom_check_a1,
            default_axiom_check_a2,
            default_axiom_check_a3,
            default_axiom_check_a4,
            default_axiom_check_a5,
        );

        // Now that implementations exist, checks should succeed
        assert!(checker.check_a1().is_ok());
        assert!(checker.check_a2().is_ok());
        assert!(checker.check_a3().is_ok());
        assert!(checker.check_a4().is_ok());
        assert!(checker.check_a5().is_ok());
    }

    #[test]
    fn axiom_a1_well_foundedness() {
        let checker = AxiomChecker::new(
            default_axiom_check_a1,
            default_axiom_check_a2,
            default_axiom_check_a3,
            default_axiom_check_a4,
            default_axiom_check_a5,
        );
        
        let result = checker.check_a1().expect("A1 check failed");
        assert!(result, "A1 (Well-Foundedness) should hold for all elements");
    }

    #[test]
    fn axiom_a3_substrate_stability() {
        let checker = AxiomChecker::new(
            default_axiom_check_a1,
            default_axiom_check_a2,
            default_axiom_check_a3,
            default_axiom_check_a4,
            default_axiom_check_a5,
        );
        
        let result = checker.check_a3().expect("A3 check failed");
        assert!(result, "A3 (Substrate Stability) should hold for all substrate elements");
    }

    #[test]
    fn check_all_axioms() {
        let checker = AxiomChecker::new(
            default_axiom_check_a1,
            default_axiom_check_a2,
            default_axiom_check_a3,
            default_axiom_check_a4,
            default_axiom_check_a5,
        );
        
        let all_valid = checker.check_all().expect("check_all failed");
        assert!(all_valid, "All five axioms should be satisfied");
    }
}
