//! Semantic category 𝒞_P and monoidal lift (§7-§9).
//!
//! The monoidal lift takes the substrate monoid (S, ⊕) from Layer 1 and lifts it
//! to a strict monoidal structure on the semantic category 𝒞_P.
//!
//! # Key Structures
//!
//! - §7: Semantic category 𝒞_P with objects and morphisms respecting equivalence
//! - §8: Tensor product on 𝒞_P derived from substrate ⊕
//! - §9: Strict monoidal category (associativity and unit are equalities, not isomorphisms)

use crate::error::{CrptError, ErrorKind, ErrorContext};
use crate::storage::ElementHandle;

/// Object in semantic category 𝒞_P: equivalence class [x].
/// Objects are uniquely determined by their projection P(x).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticObject {
    /// Representative element from the equivalence class
    representative: ElementHandle,
}

impl SemanticObject {
    /// Create semantic object from representative element.
    /// All elements with same projection form same object.
    pub fn new(representative: ElementHandle) -> Self {
        SemanticObject { representative }
    }

    pub fn representative(&self) -> ElementHandle {
        self.representative
    }
}

/// Morphism in semantic category 𝒞_P.
/// f: X → Y where X = [x], Y = [y]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticMorphism {
    source: ElementHandle,
    target: ElementHandle,
}

impl SemanticMorphism {
    /// Create morphism respecting equivalence classes.
    pub fn new(source: ElementHandle, target: ElementHandle) -> Self {
        SemanticMorphism { source, target }
    }

    pub fn source(&self) -> ElementHandle {
        self.source
    }

    pub fn target(&self) -> ElementHandle {
        self.target
    }

    /// Composition of morphisms.
    pub fn compose(&self, other: SemanticMorphism) -> Result<SemanticMorphism, CrptError> {
        if self.target != other.source {
            return Err(CrptError::new(
                ErrorKind::MorphismInvalid,
                ErrorContext::new("compose", "morphism", "incompatible domains for composition"),
            ));
        }
        Ok(SemanticMorphism {
            source: self.source,
            target: other.target,
        })
    }
}

/// Tensor product on semantic category 𝒞_P.
/// X ⊗ Y := [x ⊕ y] for X = [x], Y = [y]
/// Definition 8.1: ⊗ on 𝒞_P is derived from substrate ⊕.
#[derive(Debug, Clone, Copy)]
pub struct TensorProduct {
    left: SemanticObject,
    right: SemanticObject,
}

impl TensorProduct {
    /// Create tensor product from two semantic objects.
    pub fn new(left: SemanticObject, right: SemanticObject) -> Self {
        TensorProduct { left, right }
    }

    pub fn left(&self) -> SemanticObject {
        self.left
    }

    pub fn right(&self) -> SemanticObject {
        self.right
    }
}

/// Default tensor application (unimplemented - must go through CrptEngine).
pub fn default_tensor_apply(
    _left: SemanticObject,
    _right: SemanticObject,
) -> Result<SemanticObject, CrptError> {
    Err(CrptError::new(
        ErrorKind::OperationUndefined,
        ErrorContext::new("tensor_apply", "monoidal", "tensor operation not implemented"),
    ))
}

/// Concrete tensor application using substrate addition.
/// Implements tensor product on semantic category 𝒞_P:
/// [x] ⊗ [y] := [P(x ⊕ y)] where ⊕ is substrate addition.
///
/// This is accessed through CrptEngine only and uses actual substrate operations.
pub fn concrete_tensor_apply(
    left: SemanticObject,
    right: SemanticObject,
) -> Result<SemanticObject, CrptError> {
    use crate::crpt_comp::substrate_add;
    
    let left_elem = left.representative();
    let right_elem = right.representative();
    
    // Apply substrate addition
    let result_elem = substrate_add(left_elem, right_elem)?;
    
    // Result is already a substrate element due to closure (Theorem 6.2)
    Ok(SemanticObject::new(result_elem))
}

/// Strict monoidal category (𝒞_P, ⊗).
/// Theorem 9.1: The tensor satisfies associativity and unit as EQUALITIES, not isomorphisms.
#[derive(Debug, Clone)]
pub struct StrictMonoidalCategory {
    tensor_fn: fn(SemanticObject, SemanticObject) -> Result<SemanticObject, CrptError>,
    unit_element: SemanticObject,
}

impl StrictMonoidalCategory {
    /// Create strict monoidal category with given tensor and unit.
    pub fn new(
        tensor_fn: fn(SemanticObject, SemanticObject) -> Result<SemanticObject, CrptError>,
        unit_element: SemanticObject,
    ) -> Self {
        StrictMonoidalCategory {
            tensor_fn,
            unit_element,
        }
    }

    /// Apply tensor product.
    pub fn tensor(
        &self,
        left: SemanticObject,
        right: SemanticObject,
    ) -> Result<SemanticObject, CrptError> {
        (self.tensor_fn)(left, right)
    }

    pub fn unit(&self) -> SemanticObject {
        self.unit_element
    }

    /// Verify Theorem 9.1 (Associativity as EQUALITY):
    /// (X ⊗ Y) ⊗ Z = X ⊗ (Y ⊗ Z) (exact equality, not isomorphism)
    pub fn verify_strict_associativity(
        &self,
        x: SemanticObject,
        y: SemanticObject,
        z: SemanticObject,
    ) -> Result<bool, CrptError> {
        let xy = self.tensor(x, y)?;
        let xy_z = self.tensor(xy, z)?;

        let yz = self.tensor(y, z)?;
        let x_yz = self.tensor(x, yz)?;

        // In STRICT monoidal, these must be equal, not just isomorphic
        Ok(xy_z == x_yz)
    }

    /// Verify Theorem 9.1 (Unit laws as EQUALITY):
    /// I ⊗ X = X and X ⊗ I = X (exact equality)
    pub fn verify_strict_unit_laws(
        &self,
        x: SemanticObject,
    ) -> Result<bool, CrptError> {
        let unit_x = self.tensor(self.unit(), x)?;
        let x_unit = self.tensor(x, self.unit())?;

        // Must be equal (not just isomorphic)
        Ok(unit_x == x && x_unit == x)
    }

    /// Verify full strict monoidal structure.
    pub fn verify_strict_monoidal_structure(
        &self,
        x: SemanticObject,
        y: SemanticObject,
        z: SemanticObject,
    ) -> Result<bool, CrptError> {
        let assoc = self.verify_strict_associativity(x, y, z)?;
        let units = self.verify_strict_unit_laws(x)?;

        Ok(assoc && units)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semantic_object_creation() {
        let obj = SemanticObject::new(ElementHandle::new(5));
        assert_eq!(obj.representative(), ElementHandle::new(5));
    }

    #[test]
    fn semantic_object_equality() {
        let obj1 = SemanticObject::new(ElementHandle::new(5));
        let obj2 = SemanticObject::new(ElementHandle::new(5));
        assert_eq!(obj1, obj2);
    }

    #[test]
    fn semantic_morphism_creation() {
        let morph = SemanticMorphism::new(ElementHandle::new(1), ElementHandle::new(2));
        assert_eq!(morph.source(), ElementHandle::new(1));
        assert_eq!(morph.target(), ElementHandle::new(2));
    }

    #[test]
    fn semantic_morphism_composition() {
        let f = SemanticMorphism::new(ElementHandle::new(1), ElementHandle::new(2));
        let g = SemanticMorphism::new(ElementHandle::new(2), ElementHandle::new(3));

        let composition = f.compose(g).expect("composition failed");
        assert_eq!(composition.source(), ElementHandle::new(1));
        assert_eq!(composition.target(), ElementHandle::new(3));
    }

    #[test]
    fn semantic_morphism_composition_incompatible() {
        let f = SemanticMorphism::new(ElementHandle::new(1), ElementHandle::new(2));
        let g = SemanticMorphism::new(ElementHandle::new(3), ElementHandle::new(4));

        let result = f.compose(g);
        assert!(result.is_err());
    }

    #[test]
    fn tensor_product_creation() {
        let x = SemanticObject::new(ElementHandle::new(1));
        let y = SemanticObject::new(ElementHandle::new(2));
        let tensor = TensorProduct::new(x, y);

        assert_eq!(tensor.left(), x);
        assert_eq!(tensor.right(), y);
    }

    #[test]
    fn strict_monoidal_category_creation() {
        let unit = SemanticObject::new(ElementHandle::new(0));
        let cat = StrictMonoidalCategory::new(default_tensor_apply, unit);

        assert_eq!(cat.unit(), unit);
    }

    #[test]
    fn strict_monoidal_tensor_error() {
        let unit = SemanticObject::new(ElementHandle::new(0));
        let cat = StrictMonoidalCategory::new(default_tensor_apply, unit);

        let x = SemanticObject::new(ElementHandle::new(1));
        let y = SemanticObject::new(ElementHandle::new(2));

        let result = cat.tensor(x, y);
        assert!(result.is_err());
    }

    #[test]
    fn strict_monoidal_associativity_error() {
        let unit = SemanticObject::new(ElementHandle::new(0));
        let cat = StrictMonoidalCategory::new(default_tensor_apply, unit);

        let x = SemanticObject::new(ElementHandle::new(1));
        let y = SemanticObject::new(ElementHandle::new(2));
        let z = SemanticObject::new(ElementHandle::new(3));

        let result = cat.verify_strict_associativity(x, y, z);
        assert!(result.is_err());
    }

    #[test]
    fn strict_monoidal_unit_laws_error() {
        let unit = SemanticObject::new(ElementHandle::new(0));
        let cat = StrictMonoidalCategory::new(default_tensor_apply, unit);

        let x = SemanticObject::new(ElementHandle::new(1));
        let result = cat.verify_strict_unit_laws(x);
        assert!(result.is_err());
    }
}
