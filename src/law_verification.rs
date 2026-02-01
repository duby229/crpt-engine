//! Law verification for CRPT Engine.
//!
//! Verifies categorical laws: associativity, identity, composition closure, etc.

use crate::error::CrptError;

/// Result of a law verification check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerificationResult {
    Valid,
    Invalid,
    IncompleteData,
}

impl VerificationResult {
    pub fn is_valid(self) -> bool {
        self == VerificationResult::Valid
    }

    pub fn is_invalid(self) -> bool {
        self == VerificationResult::Invalid
    }

    pub fn is_incomplete(self) -> bool {
        self == VerificationResult::IncompleteData
    }
}

/// Law verification function pointer type.
pub type VerifyLawFn = fn() -> Result<VerificationResult, CrptError>;

/// Law verifier handler using function pointers.
pub struct LawVerifier {
    verify_associativity: VerifyLawFn,
    verify_identity: VerifyLawFn,
    verify_closure: VerifyLawFn,
    verify_reduction: VerifyLawFn,
}

impl LawVerifier {
    /// Create new law verifier with function pointer handlers.
    pub fn new(
        verify_associativity: VerifyLawFn,
        verify_identity: VerifyLawFn,
        verify_closure: VerifyLawFn,
        verify_reduction: VerifyLawFn,
    ) -> Self {
        LawVerifier {
            verify_associativity,
            verify_identity,
            verify_closure,
            verify_reduction,
        }
    }

    /// Verify associativity law: (x ⊗ y) ⊗ z = x ⊗ (y ⊗ z).
    pub fn verify_associativity(&self) -> Result<VerificationResult, CrptError> {
        (self.verify_associativity)()
    }

    /// Verify identity law: ∃id. id ⊗ x = x = x ⊗ id.
    pub fn verify_identity(&self) -> Result<VerificationResult, CrptError> {
        (self.verify_identity)()
    }

    /// Verify composition closure: ∀x,y. x ⊗ y is defined.
    pub fn verify_closure(&self) -> Result<VerificationResult, CrptError> {
        (self.verify_closure)()
    }

    /// Verify reduction well-foundedness: ∀x. ∃n. δⁿ(x) ∈ S.
    pub fn verify_reduction(&self) -> Result<VerificationResult, CrptError> {
        (self.verify_reduction)()
    }
}

/// Default law verifier (returns incomplete).
pub fn default_verify_law() -> Result<VerificationResult, CrptError> {
    Ok(VerificationResult::IncompleteData)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verification_result_checks() {
        let valid = VerificationResult::Valid;
        assert!(valid.is_valid());
        assert!(!valid.is_invalid());
        assert!(!valid.is_incomplete());

        let invalid = VerificationResult::Invalid;
        assert!(!invalid.is_valid());
        assert!(invalid.is_invalid());
        assert!(!invalid.is_incomplete());
    }

    #[test]
    fn law_verifier_creation() {
        let verifier = LawVerifier::new(
            default_verify_law,
            default_verify_law,
            default_verify_law,
            default_verify_law,
        );

        let result = verifier.verify_associativity().expect("verification failed");
        assert_eq!(result, VerificationResult::IncompleteData);
    }
}
