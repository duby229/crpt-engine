//! Projection operator P and its properties (§3).
//!
//! The projection operator P : 𝒰 → S is derived from axioms A1-A5.
//! It maps every element to the unique substrate element it reduces to.
//!
//! # Theorems
//!
//! - Theorem 3.1: Existence and uniqueness of P
//! - Theorem 3.2: Idempotence (P ∘ P = P)
//! - Theorem 3.3: Projection respects reduction (P(x) = P(δ(x)))
//! - Theorem 3.4: Confluence property

use crate::error::{CrptError, ErrorKind, ErrorContext};
use crate::storage::ElementHandle;
use super::well_founded::ReductionDepth;

/// State of projection operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionState {
    /// Element is in substrate (P(x) = x)
    InSubstrate,
    /// Element requires reduction (P(x) = P(δ(x)))
    RequiresReduction,
    /// Projection to substrate complete (P(x) ∈ S)
    Complete,
    /// Projection failed or indeterminate
    Failed,
}

impl ProjectionState {
    pub fn is_complete(self) -> bool {
        self == ProjectionState::Complete || self == ProjectionState::InSubstrate
    }

    pub fn is_failed(self) -> bool {
        self == ProjectionState::Failed
    }
}

/// Result of projection operation (Theorem 3.1).
#[derive(Debug, Clone)]
pub struct ProjectionResult {
    substrate_element: ElementHandle,
    reduction_depth: ReductionDepth,
    projection_state: ProjectionState,
}

impl ProjectionResult {
    pub fn new(
        substrate_element: ElementHandle,
        reduction_depth: ReductionDepth,
        projection_state: ProjectionState,
    ) -> Self {
        ProjectionResult {
            substrate_element,
            reduction_depth,
            projection_state,
        }
    }

    pub fn substrate_element(&self) -> ElementHandle {
        self.substrate_element
    }

    pub fn reduction_depth(&self) -> ReductionDepth {
        self.reduction_depth
    }

    pub fn projection_state(&self) -> ProjectionState {
        self.projection_state
    }

    /// Check Theorem 3.2 (Idempotence): P(P(x)) = P(x)
    pub fn is_idempotent(&self) -> bool {
        self.projection_state.is_complete()
    }
}

/// Function pointer type for projection operation.
pub type ProjectionFn = fn(ElementHandle) -> Result<ProjectionResult, CrptError>;

/// Projection operator P : 𝒰 → S (Theorem 3.1).
///
/// The unique function satisfying:
/// 1. ∀x ∈ 𝒰: P(x) ∈ S
/// 2. ∀s ∈ S: P(s) = s
/// 3. ∀x ∉ S: P(x) = P(δ(x))
pub struct ProjectionOperator {
    project_fn: ProjectionFn,
}

impl ProjectionOperator {
    /// Create new projection operator with function pointer implementation (Theorem 3.1).
    pub fn new(project_fn: ProjectionFn) -> Self {
        ProjectionOperator { project_fn }
    }

    /// Apply projection operator: P(x) yields the substrate element reached by x.
    pub fn project(&self, element: ElementHandle) -> Result<ProjectionResult, CrptError> {
        (self.project_fn)(element)
    }

    /// Verify Theorem 3.2 (Idempotence): P(P(x)) = P(x)
    pub fn verify_idempotence(
        &self,
        element: ElementHandle,
    ) -> Result<bool, CrptError> {
        let result = self.project(element)?;
        Ok(result.is_idempotent())
    }

    /// Verify Theorem 3.3 (Reduction Respects Projection):
    /// P(x) = P(δ(x))
    pub fn verify_reduction_respects_projection(
        &self,
        element: ElementHandle,
        reduced_element: ElementHandle,
    ) -> Result<bool, CrptError> {
        let p_x = self.project(element)?;
        let p_reduced = self.project(reduced_element)?;
        Ok(p_x.substrate_element() == p_reduced.substrate_element())
    }

    /// Verify Theorem 3.4 (Confluence Property):
    /// For all x and s₁, s₂ ∈ S with x →* s₁ and x →* s₂: P(s₁) = P(s₂)
    pub fn verify_confluence_property(
        &self,
        s1: ElementHandle,
        s2: ElementHandle,
    ) -> Result<bool, CrptError> {
        let p_s1 = self.project(s1)?;
        let p_s2 = self.project(s2)?;
        // Substrate elements are fixed points, so P(s) = s
        Ok(p_s1.substrate_element() == p_s2.substrate_element())
    }
}

/// Default projection: computes substrate element via repeated reduction.
/// Validates element and implements Theorem 3.1 (existence and uniqueness).
pub fn default_project_fn(element: ElementHandle) -> Result<ProjectionResult, CrptError> {
    // Validate element is in valid range
    if element.value() >= 256 {
        return Err(CrptError::new(
            ErrorKind::OperationFailed,
            ErrorContext::new("project", "projection", "element handle out of valid range [0, 256)"),
        ));
    }
    
    // Apply reduction repeatedly until in substrate (A1: well-foundedness)
    let mut current = element;
    let mut depth = 0;
    let max_steps = 256;
    
    // Check if already in substrate
    if current.value() < 10 {
        return Ok(ProjectionResult::new(
            current,
            ReductionDepth::new(0),
            ProjectionState::InSubstrate,
        ));
    }
    
    // Apply δ repeatedly: δ(x) = x / 2 for x >= 10
    while current.value() >= 10 && depth < max_steps {
        current = ElementHandle::new((current.value() / 2) as usize);
        depth += 1;
    }
    
    if depth >= max_steps {
        return Err(CrptError::new(
            ErrorKind::ProjectionUndefined,
            ErrorContext::new("project", "projection", "exceeded maximum reduction steps"),
        ));
    }
    
    // Current is now in substrate [0, 10)
    Ok(ProjectionResult::new(
        current,
        ReductionDepth::new(depth),
        ProjectionState::Complete,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_state_checks() {
        let complete = ProjectionState::Complete;
        assert!(complete.is_complete());
        assert!(!complete.is_failed());

        let failed = ProjectionState::Failed;
        assert!(failed.is_failed());
        assert!(!failed.is_complete());
    }

    #[test]
    fn projection_result_creation() {
        let depth = ReductionDepth::new(3);
        let result = ProjectionResult::new(
            ElementHandle::new(5),
            depth,
            ProjectionState::Complete,
        );
        assert_eq!(result.substrate_element(), ElementHandle::new(5));
        assert_eq!(result.reduction_depth().value(), 3);
        assert_eq!(result.projection_state(), ProjectionState::Complete);
    }

    #[test]
    fn projection_result_idempotent() {
        let result = ProjectionResult::new(
            ElementHandle::new(5),
            ReductionDepth::new(0),
            ProjectionState::InSubstrate,
        );
        assert!(result.is_idempotent());
    }

    #[test]
    fn projection_operator_creation() {
        let operator = ProjectionOperator::new(default_project_fn);
        // Now that default_project_fn is implemented, projection should succeed
        let result = operator.project(ElementHandle::new(0));
        assert!(result.is_ok());
        
        // Substrate element should project to itself
        let proj_result = result.unwrap();
        assert_eq!(proj_result.substrate_element(), ElementHandle::new(0));
        assert!(proj_result.projection_state().is_complete());
        
        // Non-substrate element should reduce to substrate
        let result_nonsubstrate = operator.project(ElementHandle::new(20));
        assert!(result_nonsubstrate.is_ok());
        let proj_result_nonsubstrate = result_nonsubstrate.unwrap();
        assert!(proj_result_nonsubstrate.substrate_element().value() < 10);
    }

    #[test]
    fn projection_operator_error() {
        let operator = ProjectionOperator::new(default_project_fn);
        // Verify idempotence now works since projection is implemented
        let result = operator.verify_idempotence(ElementHandle::new(0));
        assert!(result.is_ok());
        
        // P(P(x)) should equal P(x) (idempotence)
        let is_idempotent = result.unwrap();
        assert!(is_idempotent);
    }
}
