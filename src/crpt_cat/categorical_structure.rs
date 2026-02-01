//! Categorical structures for Categorical Projection.
//!
//! Category, functor, and natural transformation structures built on
//! top of Compositional Projection.

use crate::storage::ElementHandle;

/// Category structure in Categorical Projection.
pub struct CategoryStructure {
    objects: [Option<ElementHandle>; 64],
    object_count: usize,
}

impl CategoryStructure {
    /// Create new category structure.
    pub fn new() -> Self {
        CategoryStructure {
            objects: [None; 64],
            object_count: 0,
        }
    }

    /// Add object to category.
    pub fn add_object(&mut self, object: ElementHandle) -> Result<(), crate::error::CrptError> {
        if self.object_count >= 64 {
            return Err(crate::error::CrptError::new(
                crate::error::ErrorKind::StorageFull,
                crate::error::ErrorContext::new(
                    "add_object",
                    "categorical_structure",
                    "category object capacity exceeded",
                ),
            ));
        }

        self.objects[self.object_count] = Some(object);
        self.object_count += 1;

        Ok(())
    }

    pub fn object_count(&self) -> usize {
        self.object_count
    }
}

impl Default for CategoryStructure {
    fn default() -> Self {
        Self::new()
    }
}

/// Functor structure in Categorical Projection.
pub struct FunctorStructure {
    source_category: Option<ElementHandle>,
    target_category: Option<ElementHandle>,
    object_mappings: [Option<(ElementHandle, ElementHandle)>; 32],
    mapping_count: usize,
}

impl FunctorStructure {
    /// Create new functor structure.
    pub fn new(source_category: ElementHandle, target_category: ElementHandle) -> Self {
        FunctorStructure {
            source_category: Some(source_category),
            target_category: Some(target_category),
            object_mappings: [None; 32],
            mapping_count: 0,
        }
    }

    /// Add object mapping to functor.
    pub fn add_object_mapping(
        &mut self,
        source: ElementHandle,
        target: ElementHandle,
    ) -> Result<(), crate::error::CrptError> {
        if self.mapping_count >= 32 {
            return Err(crate::error::CrptError::new(
                crate::error::ErrorKind::StorageFull,
                crate::error::ErrorContext::new(
                    "add_object_mapping",
                    "categorical_structure",
                    "functor mapping capacity exceeded",
                ),
            ));
        }

        self.object_mappings[self.mapping_count] = Some((source, target));
        self.mapping_count += 1;

        Ok(())
    }

    pub fn source_category(&self) -> Option<ElementHandle> {
        self.source_category
    }

    pub fn target_category(&self) -> Option<ElementHandle> {
        self.target_category
    }

    pub fn mapping_count(&self) -> usize {
        self.mapping_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_structure_creation() {
        let category = CategoryStructure::new();
        assert_eq!(category.object_count(), 0);
    }

    #[test]
    fn category_add_object() {
        let mut category = CategoryStructure::new();
        category
            .add_object(ElementHandle::new(0))
            .expect("add failed");
        assert_eq!(category.object_count(), 1);
    }

    #[test]
    fn functor_structure_creation() {
        let functor = FunctorStructure::new(ElementHandle::new(0), ElementHandle::new(1));
        assert_eq!(functor.mapping_count(), 0);
        assert_eq!(functor.source_category(), Some(ElementHandle::new(0)));
        assert_eq!(functor.target_category(), Some(ElementHandle::new(1)));
    }

    #[test]
    fn functor_add_mapping() {
        let mut functor = FunctorStructure::new(ElementHandle::new(0), ElementHandle::new(1));
        functor
            .add_object_mapping(ElementHandle::new(2), ElementHandle::new(3))
            .expect("add failed");
        assert_eq!(functor.mapping_count(), 1);
    }
}
