//! Substrate and substrate elements (§6).
//!
//! S ⊆ 𝒰 is the distinguished substrate where reduction terminates.
//! Substrate elements satisfy A3: δ(s) = s for all s ∈ S.
//!
//! # Properties
//!
//! - Theorem 6.2: Closure - ∀a, b ∈ S: a ⊕ b ∈ S
//! - Theorem 6.4: Associativity - (a ⊕ b) ⊕ c = a ⊕ (b ⊕ c)
//! - Theorem 6.5: Unique unit element 0 ∈ S
//! - Theorem 6.7: (S, ⊕) is a monoid

use crate::error::{CrptError, ErrorKind, ErrorContext};
use crate::storage::ElementHandle;

/// Substrate element marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubstrateElement {
    handle: ElementHandle,
}

impl SubstrateElement {
    /// Create substrate element from handle.
    pub fn new(handle: ElementHandle) -> Self {
        SubstrateElement { handle }
    }

    pub fn handle(&self) -> ElementHandle {
        self.handle
    }
}

/// Function pointer type for substrate operation ⊕.
/// Definition 6.1: a ⊕ b := P(a ⊗ b) for a, b ∈ S
pub type SubstrateOpFn = fn(ElementHandle, ElementHandle) -> Result<ElementHandle, CrptError>;

/// Substrate operation ⊕ : S × S → S (Definition 6.1).
///
/// Defined as: a ⊕ b := P(a ⊗ b)
/// Where P is the projection operator and ⊗ is the compositional operation.
#[derive(Debug, Clone)]
pub struct SubstrateOperation {
    op_fn: SubstrateOpFn,
}

impl SubstrateOperation {
    /// Create new substrate operation with function pointer (Theorem 6.2).
    pub fn new(op_fn: SubstrateOpFn) -> Self {
        SubstrateOperation { op_fn }
    }

    /// Apply substrate operation: a ⊕ b
    pub fn apply(&self, a: ElementHandle, b: ElementHandle) -> Result<ElementHandle, CrptError> {
        (self.op_fn)(a, b)
    }

    /// Verify Theorem 6.2 (Closure): ∀a, b ∈ S: a ⊕ b ∈ S
    /// The operation should return a substrate element (or error if not in substrate).
    pub fn verify_closure(
        &self,
        a: ElementHandle,
        b: ElementHandle,
        substrate: &Substrate,
    ) -> Result<bool, CrptError> {
        let result = self.apply(a, b)?;
        Ok(substrate.contains(result))
    }

    /// Verify Theorem 6.4 (Associativity): (a ⊕ b) ⊕ c = a ⊕ (b ⊕ c)
    pub fn verify_associativity(
        &self,
        a: ElementHandle,
        b: ElementHandle,
        c: ElementHandle,
    ) -> Result<bool, CrptError> {
        let ab = self.apply(a, b)?;
        let ab_c = self.apply(ab, c)?;

        let bc = self.apply(b, c)?;
        let a_bc = self.apply(a, bc)?;

        Ok(ab_c == a_bc)
    }

    /// Verify Theorem 6.5 (Unit Element): 0 is a left and right unit
    /// a ⊕ 0 = a and 0 ⊕ a = a
    pub fn verify_unit_element(
        &self,
        a: ElementHandle,
        zero: ElementHandle,
    ) -> Result<bool, CrptError> {
        let a_zero = self.apply(a, zero)?;
        let zero_a = self.apply(zero, a)?;

        Ok(a_zero == a && zero_a == a)
    }

    /// Verify Theorem 6.7 (Monoid Structure):
    /// Combine closure, associativity, and unit element into one check.
    pub fn verify_monoid_structure(
        &self,
        a: ElementHandle,
        b: ElementHandle,
        c: ElementHandle,
        zero: ElementHandle,
        substrate: &Substrate,
    ) -> Result<bool, CrptError> {
        let closure = self.verify_closure(a, b, substrate)?;
        let assoc = self.verify_associativity(a, b, c)?;
        let unit = self.verify_unit_element(a, zero)?;

        Ok(closure && assoc && unit)
    }
}

/// Substrate container (Definition 6.1 context).
pub struct Substrate {
    elements: [Option<SubstrateElement>; 256],
    count: usize,
}

/// Default substrate operation (unimplemented).
pub fn default_substrate_op(
    _a: ElementHandle,
    _b: ElementHandle,
) -> Result<ElementHandle, CrptError> {
    Err(CrptError::new(
        ErrorKind::OperationUndefined,
        ErrorContext::new("substrate_op", "operation", "substrate operation not implemented"),
    ))
}

impl Substrate {
    /// Create new substrate.
    pub fn new() -> Self {
        Substrate {
            elements: [None; 256],
            count: 0,
        }
    }

    /// Add element to substrate.
    pub fn add_element(&mut self, element: SubstrateElement) -> Result<(), crate::error::CrptError> {
        if self.count >= 256 {
            return Err(crate::error::CrptError::new(
                crate::error::ErrorKind::StorageFull,
                crate::error::ErrorContext::new(
                    "add_element",
                    "substrate",
                    "substrate capacity exhausted",
                ),
            ));
        }

        self.elements[self.count] = Some(element);
        self.count += 1;

        Ok(())
    }

    /// Check if element is in substrate.
    pub fn contains(&self, handle: ElementHandle) -> bool {
        for opt_elem in self.elements.iter().take(self.count) {
            if let Some(elem) = opt_elem {
                if elem.handle() == handle {
                    return true;
                }
            }
        }
        false
    }

    pub fn count(&self) -> usize {
        self.count
    }
}

impl Default for Substrate {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substrate_element_creation() {
        let handle = ElementHandle::new(0);
        let elem = SubstrateElement::new(handle);
        assert_eq!(elem.handle(), handle);
    }

    #[test]
    fn substrate_creation() {
        let substrate = Substrate::new();
        assert_eq!(substrate.count(), 0);
    }

    #[test]
    fn substrate_add_element() {
        let mut substrate = Substrate::new();
        let elem = SubstrateElement::new(ElementHandle::new(0));

        substrate.add_element(elem).expect("add failed");
        assert_eq!(substrate.count(), 1);
        assert!(substrate.contains(ElementHandle::new(0)));
    }

    #[test]
    fn substrate_overflow() {
        let mut substrate = Substrate::new();
        for i in 0..256 {
            let elem = SubstrateElement::new(ElementHandle::new(i));
            substrate.add_element(elem).expect("add failed");
        }

        let result = substrate.add_element(SubstrateElement::new(ElementHandle::new(256)));
        assert!(result.is_err());
    }

    #[test]
    fn substrate_operation_creation() {
        let op = SubstrateOperation::new(default_substrate_op);
        let result = op.apply(ElementHandle::new(0), ElementHandle::new(1));
        assert!(result.is_err());
    }

    #[test]
    fn substrate_operation_closure_error() {
        let substrate = Substrate::new();
        let op = SubstrateOperation::new(default_substrate_op);
        let result = op.verify_closure(ElementHandle::new(0), ElementHandle::new(1), &substrate);
        assert!(result.is_err());
    }

    #[test]
    fn substrate_operation_associativity_error() {
        let op = SubstrateOperation::new(default_substrate_op);
        let result = op.verify_associativity(
            ElementHandle::new(0),
            ElementHandle::new(1),
            ElementHandle::new(2),
        );
        assert!(result.is_err());
    }

    #[test]
    fn substrate_operation_unit_error() {
        let op = SubstrateOperation::new(default_substrate_op);
        let result = op.verify_unit_element(ElementHandle::new(0), ElementHandle::new(1));
        assert!(result.is_err());
    }
}
