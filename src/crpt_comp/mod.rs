//! Compositional Projection Layer (A1-A5 Axioms)
//!
//! First layer: axioms A1-A5, projection operator P, semantic equivalence, substrate operations.
//! All implementations must satisfy the five axioms exactly.
//!
//! # Organization
//!
//! - **axioms.rs**: Axiom definitions and verification infrastructure
//! - **well_founded.rs**: Well-foundedness and reduction depth (Theorem 2.3, A1)
//! - **computation.rs**: Concrete implementations of P, ≈, ⊕ with full theorem verification
//! - **projection.rs**: Projection operator P and properties (§3)
//! - **substrate.rs**: Substrate and substrate elements (§6)
//! - **equivalence.rs**: Semantic equivalence relation (§4)
//! - **assembly_index.rs**: Assembly index complexity measure (§5)

mod axioms;
mod well_founded;
mod computation;
mod projection;
mod substrate;
mod equivalence;
mod assembly_index;
mod assembly;
mod hf_sets;

// Re-export important types and functions
pub use axioms::{Axiom, AxiomChecker};
pub use well_founded::{ReductionDepth, WellFoundedReduction, ComputeDepthFn};
pub use computation::{
    compute_projection, are_equivalent, substrate_add, in_substrate,
    verify_a1_well_foundedness, verify_a2_confluence, verify_a3_substrate_stability,
    verify_a4_countable_substrate, verify_a5_substitution_under_composition,
    verify_theorem_2_4_well_founded_induction,
    verify_theorem_3_2_idempotence, verify_theorem_3_3_respects_reduction,
    verify_theorem_4_2_reflexivity, verify_theorem_4_2_symmetry, verify_theorem_4_2_transitivity,
    verify_theorem_6_2_closure, verify_theorem_6_4_associativity, verify_theorem_6_5_unit_element,
    verify_theorem_6_7_monoid_structure,
    ReductionPath,
};
pub use projection::{ProjectionOperator, ProjectionState, ProjectionResult, ProjectionFn, default_project_fn};
pub use substrate::{Substrate, SubstrateElement, SubstrateOperation, SubstrateOpFn, default_substrate_op};
pub use equivalence::{SemanticEquivalence, EquivalenceRelation, CheckEquivalenceFn, default_check_equivalent};
pub use assembly_index::{AssemblyIndex, ComplexityMeasure};
pub use assembly::{AssemblyTree, 
    verify_theorem_5_3_assembly_index_characterization,
    verify_theorem_5_4_assembly_index_properties,
    verify_assembly_index_bounds};
pub use hf_sets::{HfSet,
    hf_membership, hf_union, hf_intersection, hf_complement,
    verify_theorem_2a3_hf_encoding_faithful,
    verify_theorem_2a4_set_operations_closed,
    verify_theorem_2a5_internal_hf_model};

#[cfg(test)]
mod tests {
    #[test]
    fn crpt_comp_module_loads() {
        assert!(true);
    }
}
