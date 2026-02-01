//! Categorical validation for CRPT Engine.
//!
//! Validates categorical structure and morphisms.

use crate::error::CrptError;
use crate::storage::ElementHandle;

/// Result of categorical validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationResult {
    Valid,
    Invalid,
    Uncertain,
}

impl ValidationResult {
    pub fn is_valid(self) -> bool {
        self == ValidationResult::Valid
    }

    pub fn is_invalid(self) -> bool {
        self == ValidationResult::Invalid
    }

    pub fn is_uncertain(self) -> bool {
        self == ValidationResult::Uncertain
    }
}

/// Validation trait (function pointer based).
pub type ValidateFn = fn(ElementHandle) -> Result<ValidationResult, CrptError>;

/// Categorical validator using function pointers.
pub struct CategoricalValidator {
    validate_object: ValidateFn,
    validate_morphism: ValidateFn,
    validate_composition: ValidateFn,
    validate_functor: ValidateFn,
}

impl CategoricalValidator {
    /// Create new validator with function pointer handlers.
    pub fn new(
        validate_object: ValidateFn,
        validate_morphism: ValidateFn,
        validate_composition: ValidateFn,
        validate_functor: ValidateFn,
    ) -> Self {
        CategoricalValidator {
            validate_object,
            validate_morphism,
            validate_composition,
            validate_functor,
        }
    }

    /// Validate that element is a valid object.
    pub fn validate_object(&self, element: ElementHandle) -> Result<ValidationResult, CrptError> {
        (self.validate_object)(element)
    }

    /// Validate that element represents a valid morphism.
    pub fn validate_morphism(&self, element: ElementHandle) -> Result<ValidationResult, CrptError> {
        (self.validate_morphism)(element)
    }

    /// Validate that composition is valid.
    pub fn validate_composition(&self, element: ElementHandle) -> Result<ValidationResult, CrptError> {
        (self.validate_composition)(element)
    }

    /// Validate that element is a valid functor.
    pub fn validate_functor(&self, element: ElementHandle) -> Result<ValidationResult, CrptError> {
        (self.validate_functor)(element)
    }
}

/// Default validator: validates element validity and basic properties.
/// Returns Valid if element is in valid range, Invalid if out of bounds.
pub fn default_validate_fn(element: ElementHandle) -> Result<ValidationResult, CrptError> {
    // Validate element is in valid range [0, 256)
    if element.value() >= 256 {
        return Ok(ValidationResult::Invalid);
    }
    
    // Element is in valid range - it can be validated as existing
    Ok(ValidationResult::Valid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_result_checks() {
        let valid = ValidationResult::Valid;
        assert!(valid.is_valid());
        assert!(!valid.is_invalid());
        assert!(!valid.is_uncertain());

        let uncertain = ValidationResult::Uncertain;
        assert!(!uncertain.is_valid());
        assert!(!uncertain.is_invalid());
        assert!(uncertain.is_uncertain());
    }

    #[test]
    fn validator_creation() {
        let validator = CategoricalValidator::new(
            default_validate_fn,
            default_validate_fn,
            default_validate_fn,
            default_validate_fn,
        );

        // Now that default_validate_fn is implemented, it validates element existence
        let result = validator
            .validate_object(ElementHandle::new(0))
            .expect("validation failed");
        // Element 0 is in valid range [0, 256), so it should be Valid
        assert_eq!(result, ValidationResult::Valid);
        
        // Test that out-of-range elements are invalid
        let result_invalid = validator
            .validate_object(ElementHandle::new(256))
            .expect("validation failed");
        assert_eq!(result_invalid, ValidationResult::Invalid);
    }
}
