//! Assembly Index: complexity measure for elements.
//!
//! AI(x) = min{depth(t) : t ∈ Assembly(x)}
//! Measures the depth of assembly tree structure.

use crate::storage::ElementHandle;

/// Assembly index (complexity measure).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AssemblyIndex {
    depth: usize,
}

impl AssemblyIndex {
    /// Create assembly index with given depth.
    pub fn new(depth: usize) -> Self {
        AssemblyIndex { depth }
    }

    pub fn depth(&self) -> usize {
        self.depth
    }

    /// Check if element is basic (AI = 0, in substrate).
    pub fn is_basic(&self) -> bool {
        self.depth == 0
    }

    /// Increment depth by one level.
    pub fn increment(&self) -> Self {
        AssemblyIndex {
            depth: self.depth.saturating_add(1),
        }
    }
}

impl Default for AssemblyIndex {
    fn default() -> Self {
        AssemblyIndex { depth: 0 }
    }
}

/// Complexity measure using function pointers.
pub type MeasureComplexityFn = fn(ElementHandle) -> Result<AssemblyIndex, crate::error::CrptError>;

/// Assembly index calculator.
pub struct ComplexityMeasure {
    measure_fn: MeasureComplexityFn,
}

impl ComplexityMeasure {
    /// Create new complexity measure with function pointer implementation.
    pub fn new(measure_fn: MeasureComplexityFn) -> Self {
        ComplexityMeasure { measure_fn }
    }

    /// Measure complexity (assembly index) of element.
    pub fn measure(&self, element: ElementHandle) -> Result<AssemblyIndex, crate::error::CrptError> {
        (self.measure_fn)(element)
    }
}

/// Default complexity measure (unimplemented).
pub fn default_measure_complexity(_element: ElementHandle) -> Result<AssemblyIndex, crate::error::CrptError> {
    Err(crate::error::CrptError::new(
        crate::error::ErrorKind::InvariantViolation,
        crate::error::ErrorContext::new(
            "measure_complexity",
            "assembly_index",
            "complexity measure not implemented",
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assembly_index_creation() {
        let ai = AssemblyIndex::new(5);
        assert_eq!(ai.depth(), 5);
        assert!(!ai.is_basic());
    }

    #[test]
    fn assembly_index_basic() {
        let ai = AssemblyIndex::new(0);
        assert!(ai.is_basic());
    }

    #[test]
    fn assembly_index_increment() {
        let ai = AssemblyIndex::new(3);
        let incremented = ai.increment();
        assert_eq!(incremented.depth(), 4);
    }

    #[test]
    fn assembly_index_ordering() {
        let ai0 = AssemblyIndex::new(0);
        let ai1 = AssemblyIndex::new(1);
        assert!(ai0 < ai1);
    }

    #[test]
    fn complexity_measure_creation() {
        let measure = ComplexityMeasure::new(default_measure_complexity);
        let result = measure.measure(ElementHandle::new(0));
        assert!(result.is_err());
    }
}
