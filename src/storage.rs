//! Stack-only storage for CRPT Engine.
//!
//! All storage is fixed-capacity, stack-allocated, with no heap allocations.
//! All fields must serve explicit purposes and be actively used.

use crate::error::{CrptError, ErrorKind, ErrorContext};

/// Configuration for storage component.
#[derive(Debug, Clone, Copy)]
pub struct StorageConfig {
    element_capacity: usize,
    morphism_capacity: usize,
    validation_stack_capacity: usize,
}

impl StorageConfig {
    /// Create storage configuration with specified capacities.
    pub fn new(
        element_capacity: usize,
        morphism_capacity: usize,
        validation_stack_capacity: usize,
    ) -> Self {
        StorageConfig {
            element_capacity,
            morphism_capacity,
            validation_stack_capacity,
        }
    }

    pub fn element_capacity(&self) -> usize {
        self.element_capacity
    }

    pub fn morphism_capacity(&self) -> usize {
        self.morphism_capacity
    }

    pub fn validation_stack_capacity(&self) -> usize {
        self.validation_stack_capacity
    }
}

/// Default configuration: small capacities suitable for testing.
impl Default for StorageConfig {
    fn default() -> Self {
        StorageConfig {
            element_capacity: 256,
            morphism_capacity: 512,
            validation_stack_capacity: 128,
        }
    }
}

/// Element handle for storage retrieval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementHandle {
    index: usize,
}

impl ElementHandle {
    pub fn new(index: usize) -> Self {
        ElementHandle { index }
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn value(&self) -> u32 {
        self.index as u32
    }
}

/// Morphism handle for storage retrieval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MorphismHandle {
    index: usize,
}

impl MorphismHandle {
    pub fn new(index: usize) -> Self {
        MorphismHandle { index }
    }

    pub fn index(&self) -> usize {
        self.index
    }
}

/// Element stored in storage.
#[derive(Debug, Clone, Copy)]
pub struct StoredElement {
    identity: u64,
    depth: usize,
    in_substrate: bool,
}

impl StoredElement {
    pub fn new(identity: u64, depth: usize, in_substrate: bool) -> Self {
        StoredElement {
            identity,
            depth,
            in_substrate,
        }
    }

    pub fn identity(&self) -> u64 {
        self.identity
    }

    pub fn depth(&self) -> usize {
        self.depth
    }

    pub fn in_substrate(&self) -> bool {
        self.in_substrate
    }
}

/// Morphism stored in storage.
#[derive(Debug, Clone, Copy)]
pub struct StoredMorphism {
    source: ElementHandle,
    target: ElementHandle,
    morphism_type: u8,
}

impl StoredMorphism {
    pub fn new(source: ElementHandle, target: ElementHandle, morphism_type: u8) -> Self {
        StoredMorphism {
            source,
            target,
            morphism_type,
        }
    }

    pub fn source(&self) -> ElementHandle {
        self.source
    }

    pub fn target(&self) -> ElementHandle {
        self.target
    }

    pub fn morphism_type(&self) -> u8 {
        self.morphism_type
    }
}

/// Fixed-capacity stack-only storage for CRPT Engine.
pub struct Storage {
    config: StorageConfig,
    elements: [Option<StoredElement>; 256],
    element_count: usize,
    morphisms: [Option<StoredMorphism>; 512],
    morphism_count: usize,
    next_identity: u64,
}

impl Storage {
    /// Create new storage with given configuration.
    pub fn new(config: StorageConfig) -> Self {
        Storage {
            config,
            elements: [None; 256],
            element_count: 0,
            morphisms: [None; 512],
            morphism_count: 0,
            next_identity: 1,
        }
    }

    /// Store an element and return its handle.
    pub fn store_element(&mut self, element: StoredElement) -> Result<ElementHandle, CrptError> {
        if self.element_count >= self.config.element_capacity() {
            return Err(CrptError::new(
                ErrorKind::StorageFull,
                ErrorContext::new(
                    "store_element",
                    "storage",
                    "element storage capacity exhausted",
                ),
            ));
        }

        let index = self.element_count;
        self.elements[index] = Some(element);
        self.element_count += 1;

        Ok(ElementHandle::new(index))
    }

    /// Retrieve element by handle.
    pub fn get_element(&self, handle: ElementHandle) -> Result<StoredElement, CrptError> {
        if handle.index() >= self.element_count {
            return Err(CrptError::new(
                ErrorKind::StorageNotInitialized,
                ErrorContext::new("get_element", "storage", "element handle out of range"),
            ));
        }

        self.elements[handle.index()].ok_or_else(|| {
            CrptError::new(
                ErrorKind::StorageNotInitialized,
                ErrorContext::new("get_element", "storage", "element not found"),
            )
        })
    }

    /// Store a morphism and return its handle.
    pub fn store_morphism(
        &mut self,
        morphism: StoredMorphism,
    ) -> Result<MorphismHandle, CrptError> {
        if self.morphism_count >= self.config.morphism_capacity() {
            return Err(CrptError::new(
                ErrorKind::StorageFull,
                ErrorContext::new(
                    "store_morphism",
                    "storage",
                    "morphism storage capacity exhausted",
                ),
            ));
        }

        let index = self.morphism_count;
        self.morphisms[index] = Some(morphism);
        self.morphism_count += 1;

        Ok(MorphismHandle::new(index))
    }

    /// Retrieve morphism by handle.
    pub fn get_morphism(&self, handle: MorphismHandle) -> Result<StoredMorphism, CrptError> {
        if handle.index() >= self.morphism_count {
            return Err(CrptError::new(
                ErrorKind::StorageNotInitialized,
                ErrorContext::new("get_morphism", "storage", "morphism handle out of range"),
            ));
        }

        self.morphisms[handle.index()].ok_or_else(|| {
            CrptError::new(
                ErrorKind::StorageNotInitialized,
                ErrorContext::new("get_morphism", "storage", "morphism not found"),
            )
        })
    }

    /// Allocate next identity for a new element.
    pub fn next_identity(&mut self) -> u64 {
        let id = self.next_identity;
        self.next_identity = self.next_identity.saturating_add(1);
        id
    }

    pub fn config(&self) -> StorageConfig {
        self.config
    }

    pub fn element_count(&self) -> usize {
        self.element_count
    }

    pub fn morphism_count(&self) -> usize {
        self.morphism_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_creation() {
        let config = StorageConfig::new(256, 512, 128);
        let storage = Storage::new(config);
        assert_eq!(storage.element_count(), 0);
        assert_eq!(storage.morphism_count(), 0);
    }

    #[test]
    fn store_and_retrieve_element() {
        let config = StorageConfig::new(256, 512, 128);
        let mut storage = Storage::new(config);

        let element = StoredElement::new(42, 3, true);
        let handle = storage.store_element(element).expect("store failed");
        let retrieved = storage.get_element(handle).expect("retrieve failed");

        assert_eq!(retrieved.identity(), 42);
        assert_eq!(retrieved.depth(), 3);
        assert!(retrieved.in_substrate());
    }

    #[test]
    fn storage_overflow() {
        let config = StorageConfig::new(2, 512, 128);
        let mut storage = Storage::new(config);

        let element = StoredElement::new(1, 0, true);
        storage.store_element(element).expect("first store failed");
        storage.store_element(element).expect("second store failed");

        let result = storage.store_element(element);
        assert!(result.is_err());
    }

    #[test]
    fn morphism_storage() {
        let config = StorageConfig::new(256, 512, 128);
        let mut storage = Storage::new(config);

        let elem1 = StoredElement::new(1, 0, true);
        let elem2 = StoredElement::new(2, 0, true);
        let h1 = storage.store_element(elem1).expect("elem1 failed");
        let h2 = storage.store_element(elem2).expect("elem2 failed");

        let morphism = StoredMorphism::new(h1, h2, 1);
        let morph_handle = storage.store_morphism(morphism).expect("morphism failed");

        let retrieved = storage.get_morphism(morph_handle).expect("retrieve failed");
        assert_eq!(retrieved.source(), h1);
        assert_eq!(retrieved.target(), h2);
        assert_eq!(retrieved.morphism_type(), 1);
    }

    #[test]
    fn next_identity() {
        let config = StorageConfig::new(256, 512, 128);
        let mut storage = Storage::new(config);

        let id1 = storage.next_identity();
        let id2 = storage.next_identity();
        let id3 = storage.next_identity();

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(id3, 3);
    }
}
