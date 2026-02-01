//! Comprehensive error handling for CRPT Engine.
//!
//! All errors must be explicitly categorized and contextualized.
//! No generic error strings; all information must be specific and actionable.

use core::fmt::{self, Display, Formatter};

/// Complete enumeration of error kinds in CRPT Engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    // Axiom violations
    AxiomA1Violation,
    AxiomA2Violation,
    AxiomA3Violation,
    AxiomA4Violation,
    AxiomA5Violation,

    // Storage errors
    StorageFull,
    StorageNotInitialized,
    StorageCapacityExceeded,

    // Composition errors
    CompositionUndefined,
    CompositionNotClosed,
    ReductionSequenceInvalid,

    // Projection errors
    ProjectionUndefined,
    ProjectionConflict,
    SubstrateUnreachable,

    // Validation errors
    ValidationFailed,
    LawViolation,
    AssociativityViolation,
    IdentityViolation,
    CommutativityViolation,

    // Equivalence errors
    EquivalenceUndefined,
    EquivalenceConflict,

    // Operation errors
    OperationUndefined,
    OperationFailed,

    // Categorical errors
    MorphismInvalid,
    FunctorInvalid,
    TransformationInvalid,

    // Configuration errors
    ConfigInvalid,
    ConfigIncomplete,

    // Internal consistency
    InvariantViolation,
    LogicError,
}

impl Display for ErrorKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let msg = match self {
            ErrorKind::AxiomA1Violation => "Axiom A1 (Well-Foundedness) violated",
            ErrorKind::AxiomA2Violation => "Axiom A2 (Confluence to Substrate) violated",
            ErrorKind::AxiomA3Violation => "Axiom A3 (Substrate Stability) violated",
            ErrorKind::AxiomA4Violation => "Axiom A4 (Countable Substrate) violated",
            ErrorKind::AxiomA5Violation => "Axiom A5 (Substitution Under Composition) violated",
            ErrorKind::StorageFull => "Storage capacity exhausted",
            ErrorKind::StorageNotInitialized => "Storage not initialized",
            ErrorKind::StorageCapacityExceeded => "Storage capacity exceeded",
            ErrorKind::CompositionUndefined => "Composition operation undefined",
            ErrorKind::CompositionNotClosed => "Composition not closed under operation",
            ErrorKind::ReductionSequenceInvalid => "Reduction sequence invalid",
            ErrorKind::ProjectionUndefined => "Projection operator undefined",
            ErrorKind::ProjectionConflict => "Projection produces conflicting results",
            ErrorKind::SubstrateUnreachable => "Substrate element unreachable",
            ErrorKind::ValidationFailed => "Validation check failed",
            ErrorKind::LawViolation => "Law violation detected",
            ErrorKind::AssociativityViolation => "Associativity law violated",
            ErrorKind::IdentityViolation => "Identity law violated",
            ErrorKind::CommutativityViolation => "Commutativity violated (where required)",
            ErrorKind::EquivalenceUndefined => "Equivalence relation undefined",
            ErrorKind::EquivalenceConflict => "Equivalence relation produces conflicting results",
            ErrorKind::OperationUndefined => "Operation undefined",
            ErrorKind::OperationFailed => "Operation failed",
            ErrorKind::MorphismInvalid => "Morphism does not satisfy requirements",
            ErrorKind::FunctorInvalid => "Functor does not satisfy requirements",
            ErrorKind::TransformationInvalid => "Natural transformation invalid",
            ErrorKind::ConfigInvalid => "Configuration parameter invalid",
            ErrorKind::ConfigIncomplete => "Configuration incomplete",
            ErrorKind::InvariantViolation => "Internal invariant violated",
            ErrorKind::LogicError => "Internal logic error",
        };
        write!(f, "{}", msg)
    }
}

/// Context for error occurrence, capturing location and details.
#[derive(Debug, Clone)]
pub struct ErrorContext {
    function: &'static str,
    module: &'static str,
    detail: [u8; 128],
    detail_len: usize,
}

impl ErrorContext {
    /// Create new error context from function name, module, and detail string.
    pub fn new(function: &'static str, module: &'static str, detail: &str) -> Self {
        let mut error_context = ErrorContext {
            function,
            module,
            detail: [0u8; 128],
            detail_len: 0,
        };

        let detail_bytes = detail.as_bytes();
        let copy_len = if detail_bytes.len() > 128 {
            128
        } else {
            detail_bytes.len()
        };

        error_context.detail[..copy_len].copy_from_slice(&detail_bytes[..copy_len]);
        error_context.detail_len = copy_len;

        error_context
    }

    pub fn function(&self) -> &'static str {
        self.function
    }

    pub fn module(&self) -> &'static str {
        self.module
    }

    pub fn detail(&self) -> &str {
        core::str::from_utf8(&self.detail[..self.detail_len]).unwrap_or("(invalid utf8)")
    }
}

impl Display for ErrorContext {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}::{} - {}",
            self.module,
            self.function,
            self.detail()
        )
    }
}

/// Complete error type for CRPT Engine.
/// Each error must have a kind, context, and no ambiguity.
#[derive(Debug, Clone)]
pub struct CrptError {
    kind: ErrorKind,
    context: ErrorContext,
}

impl CrptError {
    /// Create new CRPT error with kind and context.
    pub fn new(kind: ErrorKind, context: ErrorContext) -> Self {
        CrptError { kind, context }
    }

    /// Get the error kind.
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// Get the error context.
    pub fn context(&self) -> &ErrorContext {
        &self.context
    }
}

impl Display for CrptError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.context, self.kind)
    }
}

impl core::error::Error for CrptError {}

/// Convenience macro for creating error context.
#[macro_export]
macro_rules! error_context {
    ($detail:expr) => {
        $crate::error::ErrorContext::new(function!(), module!(), $detail)
    };
}

/// Convenience macro for creating errors.
#[macro_export]
macro_rules! crpt_error {
    ($kind:expr, $detail:expr) => {
        $crate::error::CrptError::new(
            $kind,
            $crate::error::ErrorContext::new(function!(), module!(), $detail),
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_context_creation() {
        let ctx = ErrorContext::new("test_fn", "test_mod", "test detail");
        assert_eq!(ctx.function(), "test_fn");
        assert_eq!(ctx.module(), "test_mod");
        assert_eq!(ctx.detail(), "test detail");
    }

    #[test]
    fn error_context_long_detail() {
        let long_detail = "x".repeat(200);
        let ctx = ErrorContext::new("fn", "mod", &long_detail);
        assert_eq!(ctx.detail().len(), 128);
    }

    #[test]
    fn error_kind_display() {
        let kind = ErrorKind::AxiomA1Violation;
        let display = format!("{}", kind);
        assert!(display.contains("A1"));
    }

    #[test]
    fn crpt_error_creation() {
        let ctx = ErrorContext::new("fn", "mod", "detail");
        let err = CrptError::new(ErrorKind::AxiomA1Violation, ctx);
        assert_eq!(err.kind(), ErrorKind::AxiomA1Violation);
    }
}
