//! CRPT Engine implementation.
//!
//! Main engine that orchestrates Compositional and Categorical Projection layers.
//! This is the SOLE source of truth - all operations must go through the engine.

use crate::logging::{Logger, LogLevel, default_log_sink};
use crate::storage::{Storage, StorageConfig, ElementHandle};
use crate::error::CrptError;
use crate::api_utils::ApiContext;
use crate::crpt_comp::{ReductionPath, self};

/// Engine configuration.
#[derive(Debug, Clone, Copy)]
pub struct EngineConfig {
    storage_config: StorageConfig,
    max_operation_depth: usize,
    enable_logging: bool,
}

impl EngineConfig {
    /// Create new engine configuration.
    pub fn new(storage_config: StorageConfig, max_operation_depth: usize) -> Self {
        EngineConfig {
            storage_config,
            max_operation_depth,
            enable_logging: false,
        }
    }

    /// Enable or disable logging.
    pub fn with_logging(mut self, enable: bool) -> Self {
        self.enable_logging = enable;
        self
    }

    pub fn storage_config(&self) -> StorageConfig {
        self.storage_config
    }

    pub fn max_operation_depth(&self) -> usize {
        self.max_operation_depth
    }

    pub fn logging_enabled(&self) -> bool {
        self.enable_logging
    }
}

impl Default for EngineConfig {
    fn default() -> Self {
        EngineConfig {
            storage_config: StorageConfig::default(),
            max_operation_depth: 16,
            enable_logging: false,
        }
    }
}

/// Engine state enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineState {
    Uninitialized,
    Initialized,
    Running,
    Paused,
    Failed,
}

impl EngineState {
    pub fn is_running(self) -> bool {
        self == EngineState::Running
    }

    pub fn is_initialized(self) -> bool {
        self != EngineState::Uninitialized
    }
}

/// CRPT Engine: unified interface for Compositional and Categorical Projection.
pub struct CrptEngine {
    storage: Storage,
    logger: Logger,
    api_context: ApiContext,
    state: EngineState,
}

impl CrptEngine {
    /// Create new CRPT Engine with configuration.
    pub fn new(config: EngineConfig) -> Self {
        let storage = Storage::new(config.storage_config());
        let log_level = if config.logging_enabled() {
            LogLevel::Info
        } else {
            LogLevel::Error
        };
        let logger = Logger::new(default_log_sink, log_level);
        let api_context = ApiContext::new(config.max_operation_depth());

        CrptEngine {
            storage,
            logger,
            api_context,
            state: EngineState::Initialized,
        }
    }

    /// Validate engine configuration and axioms.
    pub fn validate(&self) -> Result<bool, CrptError> {
        // Placeholder: actual validation checks all axioms
        Ok(self.state.is_initialized())
    }

    /// Get storage.
    pub fn storage(&self) -> &Storage {
        &self.storage
    }

    /// Get mutable storage.
    pub fn storage_mut(&mut self) -> &mut Storage {
        &mut self.storage
    }

    /// Get logger.
    pub fn logger(&self) -> &Logger {
        &self.logger
    }

    /// Get API context.
    pub fn api_context(&self) -> &ApiContext {
        &self.api_context
    }

    /// Get mutable API context.
    pub fn api_context_mut(&mut self) -> &mut ApiContext {
        &mut self.api_context
    }

    /// Get current engine state.
    pub fn state(&self) -> EngineState {
        self.state
    }

    /// Set engine state.
    pub fn set_state(&mut self, new_state: EngineState) {
        self.state = new_state;
    }

    // ===== COMPOSITIONAL PROJECTION API (crpt_comp) =====
    // All crpt_comp operations MUST go through the engine

    /// Compute projection P(x): unique substrate element x reduces to.
    /// Theorem 3.1 (existence/uniqueness).
    pub fn compute_projection(&self, element: ElementHandle) -> Result<ReductionPath, CrptError> {
        self.api_context.verify_depth_available()?;
        crpt_comp::compute_projection(element)
    }

    /// Check semantic equivalence: x ≈ y iff P(x) = P(y).
    /// Theorem 4.1 and 4.2.
    pub fn are_equivalent(&self, x: ElementHandle, y: ElementHandle) -> Result<bool, CrptError> {
        self.api_context.verify_depth_available()?;
        crpt_comp::are_equivalent(x, y)
    }

    /// Substrate operation: a ⊕ b := P(a ⊗ b).
    /// Definition 6.1 and Theorem 6.2 (closure).
    pub fn substrate_add(&self, a: ElementHandle, b: ElementHandle) -> Result<ElementHandle, CrptError> {
        self.api_context.verify_depth_available()?;
        crpt_comp::substrate_add(a, b)
    }

    // ===== AXIOM VERIFICATION (all 5 axioms) =====

    /// Verify Axiom A1: Well-foundedness
    /// ∀x ∈ 𝒰: ∃n ∈ ℕ: δⁿ(x) ∈ S
    pub fn verify_axiom_a1(&self, x: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_a1_well_foundedness(x)
    }

    /// Verify Axiom A2: Confluence to Substrate
    /// All reduction paths terminate at same element (uniqueness).
    pub fn verify_axiom_a2(&self, x: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_a2_confluence(x)
    }

    /// Verify Axiom A3: Substrate Stability
    /// ∀s ∈ S: δ(s) = s (substrate elements are fixed points)
    pub fn verify_axiom_a3(&self, s: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_a3_substrate_stability(s)
    }

    /// Verify Axiom A4: Countable Substrate
    /// Substrate is finite/countable with non-trivial composition
    pub fn verify_axiom_a4(&self) -> Result<bool, CrptError> {
        crpt_comp::verify_a4_countable_substrate()
    }

    /// Verify Axiom A5: Substitution Under Composition
    /// If x₁ ≈ x₂ and y₁ ≈ y₂, then x₁ ⊗ y₁ ≈ x₂ ⊗ y₂
    pub fn verify_axiom_a5(
        &self,
        x1: ElementHandle,
        x2: ElementHandle,
        y1: ElementHandle,
        y2: ElementHandle,
    ) -> Result<bool, CrptError> {
        crpt_comp::verify_a5_substitution_under_composition(x1, x2, y1, y2)
    }

    // ===== THEOREM VERIFICATION - WELL-FOUNDED STRUCTURE (Theorem 2.4) =====

    /// Verify Theorem 2.4: Well-Founded Induction
    /// For predicate φ on 𝒰, if base case holds for S and inductive step holds,
    /// then φ holds for all elements.
    pub fn verify_theorem_2_4_well_founded_induction(
        &self,
        base_case: fn(ElementHandle) -> Result<bool, CrptError>,
        inductive_step: fn(ElementHandle) -> Result<bool, CrptError>,
        test_elements: &[ElementHandle],
    ) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_2_4_well_founded_induction(base_case, inductive_step, test_elements)
    }

    // ===== THEOREM VERIFICATION (Theorems 3.1-3.4, 4.2, 6.2-6.7) =====

    /// Verify Theorem 3.2: Idempotence of P
    /// P(P(x)) = P(x)
    pub fn verify_theorem_3_2(&self, x: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_3_2_idempotence(x)
    }

    /// Verify Theorem 3.3: Projection respects reduction
    /// P(x) = P(δ(x))
    pub fn verify_theorem_3_3(&self, x: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_3_3_respects_reduction(x)
    }

    /// Verify Theorem 4.2 (Reflexivity): x ≈ x
    pub fn verify_theorem_4_2_reflexivity(&self, x: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_4_2_reflexivity(x)
    }

    /// Verify Theorem 4.2 (Symmetry): x ≈ y ⟹ y ≈ x
    pub fn verify_theorem_4_2_symmetry(&self, x: ElementHandle, y: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_4_2_symmetry(x, y)
    }

    /// Verify Theorem 4.2 (Transitivity): x ≈ y ∧ y ≈ z ⟹ x ≈ z
    pub fn verify_theorem_4_2_transitivity(
        &self,
        x: ElementHandle,
        y: ElementHandle,
        z: ElementHandle,
    ) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_4_2_transitivity(x, y, z)
    }

    /// Verify Theorem 6.2 (Closure): ∀a, b ∈ S: a ⊕ b ∈ S
    pub fn verify_theorem_6_2(&self, a: ElementHandle, b: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_6_2_closure(a, b)
    }

    /// Verify Theorem 6.4 (Associativity): (a ⊕ b) ⊕ c = a ⊕ (b ⊕ c)
    pub fn verify_theorem_6_4(
        &self,
        a: ElementHandle,
        b: ElementHandle,
        c: ElementHandle,
    ) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_6_4_associativity(a, b, c)
    }

    /// Verify Theorem 6.5 (Unit Element): 0 is identity
    pub fn verify_theorem_6_5(&self, a: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_6_5_unit_element(a)
    }

    /// Verify Theorem 6.7 (Monoid Structure)
    pub fn verify_theorem_6_7(
        &self,
        a: ElementHandle,
        b: ElementHandle,
        c: ElementHandle,
    ) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_6_7_monoid_structure(a, b, c)
    }

    // ===== ASSEMBLY INDEX API (Theorem 5.3-5.4) =====

    /// Get the assembly tree (reduction sequence) for an element.
    pub fn get_assembly_tree(&self, x: ElementHandle) -> Result<crate::crpt_comp::AssemblyTree, CrptError> {
        crate::crpt_comp::AssemblyTree::new(x)
    }

    /// Verify Theorem 5.3: Assembly Index Characterization
    /// AI(x) equals the minimum n such that δⁿ(x) ∈ S
    pub fn verify_theorem_5_3(&self, x: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_5_3_assembly_index_characterization(x)
    }

    /// Verify Theorem 5.4: Assembly Index Properties
    pub fn verify_theorem_5_4(&self, x: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_5_4_assembly_index_properties(x)
    }

    // ===== INTERNAL SET THEORY API (Theorem 2A: Hereditarily Finite Sets) =====

    /// Create HF set from representative element.
    pub fn create_hf_set(&self, representative: ElementHandle) -> crate::crpt_comp::HfSet {
        crate::crpt_comp::HfSet::new(representative)
    }

    /// Check membership in HF set.
    pub fn hf_membership(&self, element: ElementHandle, set: crate::crpt_comp::HfSet) -> Result<bool, CrptError> {
        crpt_comp::hf_membership(element, set)
    }

    /// Compute union of HF sets.
    pub fn hf_union(&self, x: ElementHandle, y: ElementHandle) -> Result<ElementHandle, CrptError> {
        crpt_comp::hf_union(x, y)
    }

    /// Compute intersection of HF sets.
    pub fn hf_intersection(&self, x: ElementHandle, y: ElementHandle) -> Result<ElementHandle, CrptError> {
        crpt_comp::hf_intersection(x, y)
    }

    /// Compute complement of HF set.
    pub fn hf_complement(&self, x: ElementHandle) -> Result<ElementHandle, CrptError> {
        crpt_comp::hf_complement(x)
    }

    /// Verify Theorem 2A.3: HF Encoding is Faithful
    pub fn verify_theorem_2a3(&self, x: crate::crpt_comp::HfSet, y: crate::crpt_comp::HfSet) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_2a3_hf_encoding_faithful(x, y)
    }

    /// Verify Theorem 2A.4: Set Operations are Closed
    pub fn verify_theorem_2a4(&self, x: ElementHandle, y: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_2a4_set_operations_closed(x, y)
    }

    /// Verify Theorem 2A.5: Internal HF Model
    pub fn verify_theorem_2a5(&self, x: ElementHandle, y: ElementHandle) -> Result<bool, CrptError> {
        crpt_comp::verify_theorem_2a5_internal_hf_model(x, y)
    }

    // ===== CATEGORICAL PROJECTION API (crpt_cat) =====
    // Monoidal lift: semantic category and strict monoidal structure

    /// Create semantic object from element (equivalence class representative).
    /// Objects in 𝒞_P are equivalence classes [x] under ≈.
    pub fn create_semantic_object(&self, element: ElementHandle) -> crate::crpt_cat::SemanticObject {
        crate::crpt_cat::SemanticObject::new(element)
    }

    /// Create morphism in semantic category 𝒞_P.
    pub fn create_semantic_morphism(
        &self,
        source: ElementHandle,
        target: ElementHandle,
    ) -> crate::crpt_cat::SemanticMorphism {
        crate::crpt_cat::SemanticMorphism::new(source, target)
    }

    /// Create tensor product of two semantic objects.
    /// X ⊗ Y in the monoidal structure.
    pub fn create_tensor_product(
        &self,
        left: crate::crpt_cat::SemanticObject,
        right: crate::crpt_cat::SemanticObject,
    ) -> crate::crpt_cat::TensorProduct {
        crate::crpt_cat::TensorProduct::new(left, right)
    }

    /// Create strict monoidal category with given tensor operation.
    pub fn create_strict_monoidal_category(
        &self,
        tensor_fn: fn(crate::crpt_cat::SemanticObject, crate::crpt_cat::SemanticObject) -> Result<crate::crpt_cat::SemanticObject, CrptError>,
        unit_element: crate::crpt_cat::SemanticObject,
    ) -> crate::crpt_cat::StrictMonoidalCategory {
        crate::crpt_cat::StrictMonoidalCategory::new(tensor_fn, unit_element)
    }

    /// Create strict monoidal category with CONCRETE tensor (using substrate_add).
    /// This provides a fully realized monoidal structure: 𝒞_P with ⊗ derived from ⊕.
    pub fn create_concrete_strict_monoidal_category(
        &self,
    ) -> crate::crpt_cat::StrictMonoidalCategory {
        let unit = self.create_semantic_object(ElementHandle::new(0)); // Identity element from substrate
        crate::crpt_cat::StrictMonoidalCategory::new(crate::crpt_cat::concrete_tensor_apply, unit)
    }

    /// Verify Theorem 9.1 (Strict Associativity):
    /// (X ⊗ Y) ⊗ Z = X ⊗ (Y ⊗ Z) as exact equality.
    pub fn verify_strict_associativity(
        &self,
        category: &crate::crpt_cat::StrictMonoidalCategory,
        x: crate::crpt_cat::SemanticObject,
        y: crate::crpt_cat::SemanticObject,
        z: crate::crpt_cat::SemanticObject,
    ) -> Result<bool, CrptError> {
        category.verify_strict_associativity(x, y, z)
    }

    /// Verify Theorem 9.1 (Strict Unit Laws):
    /// I ⊗ X = X and X ⊗ I = X as exact equality.
    pub fn verify_strict_unit_laws(
        &self,
        category: &crate::crpt_cat::StrictMonoidalCategory,
        x: crate::crpt_cat::SemanticObject,
    ) -> Result<bool, CrptError> {
        category.verify_strict_unit_laws(x)
    }

    /// Verify full Theorem 9.1 (Strict Monoidal Category Structure).
    pub fn verify_strict_monoidal_structure(
        &self,
        category: &crate::crpt_cat::StrictMonoidalCategory,
        x: crate::crpt_cat::SemanticObject,
        y: crate::crpt_cat::SemanticObject,
        z: crate::crpt_cat::SemanticObject,
    ) -> Result<bool, CrptError> {
        category.verify_strict_monoidal_structure(x, y, z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_config_creation() {
        let config = EngineConfig::default();
        assert_eq!(config.max_operation_depth(), 16);
        assert!(!config.logging_enabled());
    }

    #[test]
    fn engine_config_with_logging() {
        let config = EngineConfig::default().with_logging(true);
        assert!(config.logging_enabled());
    }

    #[test]
    fn engine_state_checks() {
        let state = EngineState::Initialized;
        assert!(state.is_initialized());
        assert!(!state.is_running());
    }

    #[test]
    fn engine_creation() {
        let config = EngineConfig::default();
        let engine = CrptEngine::new(config);
        assert_eq!(engine.state(), EngineState::Initialized);
    }

    #[test]
    fn engine_validation() {
        let config = EngineConfig::default();
        let engine = CrptEngine::new(config);
        let result = engine.validate().expect("validation failed");
        assert!(result);
    }

    #[test]
    fn engine_state_transition() {
        let config = EngineConfig::default();
        let mut engine = CrptEngine::new(config);
        engine.set_state(EngineState::Running);
        assert_eq!(engine.state(), EngineState::Running);
    }
}
