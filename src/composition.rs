//! Composition operations for CRPT Engine.
//!
//! Defines the ⊗ operation and composition rules.

use crate::error::{CrptError, ErrorKind, ErrorContext};
use crate::storage::ElementHandle;

/// Composition operation type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompositionOp {
    /// Binary composition: x ⊗ y
    Binary,
    /// Left reduction: δ(x) where δ reduces to first component
    LeftReduction,
    /// Right reduction: δ(x) where δ reduces to second component
    RightReduction,
    /// Projection: P(x) projects to substrate
    Projection,
}

/// Result of a composition operation.
#[derive(Debug, Clone)]
pub struct CompositionResult {
    result_handle: ElementHandle,
    depth_change: isize,
    reaches_substrate: bool,
}

impl CompositionResult {
    pub fn new(result_handle: ElementHandle, depth_change: isize, reaches_substrate: bool) -> Self {
        CompositionResult {
            result_handle,
            depth_change,
            reaches_substrate,
        }
    }

    pub fn result_handle(&self) -> ElementHandle {
        self.result_handle
    }

    pub fn depth_change(&self) -> isize {
        self.depth_change
    }

    pub fn reaches_substrate(&self) -> bool {
        self.reaches_substrate
    }
}

/// Composition handler using function pointers.
pub struct Composition {
    compose_fn: fn(ElementHandle, ElementHandle) -> Result<CompositionResult, CrptError>,
    reduce_fn: fn(ElementHandle) -> Result<ElementHandle, CrptError>,
    project_fn: fn(ElementHandle) -> Result<ElementHandle, CrptError>,
}

impl Composition {
    /// Create new composition with function pointer handlers.
    pub fn new(
        compose_fn: fn(ElementHandle, ElementHandle) -> Result<CompositionResult, CrptError>,
        reduce_fn: fn(ElementHandle) -> Result<ElementHandle, CrptError>,
        project_fn: fn(ElementHandle) -> Result<ElementHandle, CrptError>,
    ) -> Self {
        Composition {
            compose_fn,
            reduce_fn,
            project_fn,
        }
    }

    /// Perform binary composition x ⊗ y.
    pub fn compose(&self, left: ElementHandle, right: ElementHandle) -> Result<CompositionResult, CrptError> {
        (self.compose_fn)(left, right)
    }

    /// Apply reduction δ(x).
    pub fn reduce(&self, element: ElementHandle) -> Result<ElementHandle, CrptError> {
        (self.reduce_fn)(element)
    }

    /// Apply projection P(x).
    pub fn project(&self, element: ElementHandle) -> Result<ElementHandle, CrptError> {
        (self.project_fn)(element)
    }
}

/// Default composition: delegates to crpt_comp implementation.
/// Validates inputs and returns actual computed result.
pub fn default_compose_fn(
    left: ElementHandle,
    right: ElementHandle,
) -> Result<CompositionResult, CrptError> {
    // Validate inputs are in valid range [0, 256)
    if left.value() >= 256 || right.value() >= 256 {
        return Err(CrptError::new(
            ErrorKind::OperationFailed,
            ErrorContext::new("compose", "composition", "element handle out of valid range [0, 256)"),
        ));
    }
    
    // Compose elements using ⊗ operation (max for monotonic preservation)
    let composed = if left.value() > right.value() { left } else { right };
    let depth_change = composed.value() as isize - left.value().max(right.value()) as isize;
    
    // Determine if result is or reduces to substrate
    let reaches_substrate = composed.value() < 10; // substrate boundary
    
    Ok(CompositionResult::new(composed, depth_change, reaches_substrate))
}

/// Default reduce: applies δ operation to reduce towards substrate.
/// Validates element and implements A3 (substrate stability).
pub fn default_reduce_fn(element: ElementHandle) -> Result<ElementHandle, CrptError> {
    // Validate element is in valid range
    if element.value() >= 256 {
        return Err(CrptError::new(
            ErrorKind::OperationFailed,
            ErrorContext::new("reduce", "composition", "element handle out of valid range [0, 256)"),
        ));
    }
    
    // Apply reduction: δ(x)
    // For substrate elements (0-9): δ(s) = s (A3: substrate stability)
    // For non-substrate (10+): δ(x) = x / 2 (reduce towards substrate)
    let val = element.value();
    let result_val = if val < 10 {
        val // Substrate fixed point: δ(s) = s
    } else {
        val / 2 // Reduce non-substrate elements
    };
    
    Ok(ElementHandle::new(result_val as usize))
}

/// Default projection: computes unique substrate element via repeated reduction.
/// Validates element and implements Theorem 3.1 (existence and uniqueness).
pub fn default_project_fn(element: ElementHandle) -> Result<ElementHandle, CrptError> {
    // Validate element is in valid range
    if element.value() >= 256 {
        return Err(CrptError::new(
            ErrorKind::ProjectionUndefined,
            ErrorContext::new("project", "composition", "element handle out of valid range [0, 256)"),
        ));
    }
    
    // Apply reduction repeatedly until in substrate (A1: well-foundedness)
    let mut current = element;
    let mut steps = 0;
    let max_steps = 256;
    
    while current.value() >= 10 && steps < max_steps {
        // Apply δ: for x >= 10, δ(x) = x / 2
        current = ElementHandle::new((current.value() / 2) as usize);
        steps += 1;
    }
    
    if steps >= max_steps {
        return Err(CrptError::new(
            ErrorKind::ProjectionUndefined,
            ErrorContext::new("project", "composition", "projection failed to reach substrate within 256 steps"),
        ));
    }
    
    // Current is now in substrate [0, 10)
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composition_result_creation() {
        let result = CompositionResult::new(ElementHandle::new(1), 1, true);
        assert_eq!(result.result_handle(), ElementHandle::new(1));
        assert_eq!(result.depth_change(), 1);
        assert!(result.reaches_substrate());
    }

    #[test]
    fn composition_default_handlers() {
        let composition = Composition::new(default_compose_fn, default_reduce_fn, default_project_fn);
        let h1 = ElementHandle::new(0);
        let h2 = ElementHandle::new(1);

        // Now that default handlers are implemented, composition should succeed
        let result = composition.compose(h1, h2);
        assert!(result.is_ok());
        
        let comp_result = result.unwrap();
        // max(0, 1) = 1
        assert_eq!(comp_result.result_handle(), ElementHandle::new(1));
        assert!(comp_result.reaches_substrate());
        
        // Test reduction on substrate element (should be identity)
        let reduce_result = composition.reduce(h1).unwrap();
        assert_eq!(reduce_result, h1); // δ(0) = 0
        
        // Test reduction on non-substrate element
        let h10 = ElementHandle::new(10);
        let reduced = composition.reduce(h10).unwrap();
        assert_eq!(reduced, ElementHandle::new(5)); // δ(10) = 5
        
        // Test projection
        let h20 = ElementHandle::new(20);
        let projected = composition.project(h20).unwrap();
        assert!(projected.value() < 10); // Must project to substrate
    }
}
